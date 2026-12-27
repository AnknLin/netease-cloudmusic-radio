//! NetEase album cover fallback for the wheel icon.
//!
//! NetEase's Windows media session does not always carry a thumbnail (`thumb=False` in the SMTC test) even when the
//! song has an album cover. That leaves the wheel on the NetEase logo. This module asks NetEase's public music API for
//! the same song (search by title + artist, then song detail), downloads the album picture, and decodes it to the
//! 256x256 RGBA the wheel uses. It runs on its own thread: a slow network never holds up the link or the audio.
use crate::log;
use serde_json::Value;
use std::collections::HashSet;
use std::fmt::Write as _;
use std::sync::{mpsc, Mutex, OnceLock};

struct Request {
    key: String,
    title: String,
    artist: String,
}

/// Results by song key (the same loud::key the link uses). `None` = NetEase has no cover for this song.
static RESULTS: Mutex<Vec<(String, Option<(u64, Vec<u8>)>)>> = Mutex::new(Vec::new());
static PENDING: Mutex<Option<HashSet<String>>> = Mutex::new(None);
static TX: OnceLock<mpsc::Sender<Request>> = OnceLock::new();

/// Ask for a cover once per song. The answer is polled by art.rs on the link thread.
pub fn request(key: &str, title: &str, artist: &str) {
    if title.trim().is_empty() { return; }
    if let Ok(r) = RESULTS.lock() {
        if r.iter().any(|(k, _)| k == key) { return; }
    }
    {
        let mut p = match PENDING.lock() { Ok(p) => p, Err(_) => return };
        let p = p.get_or_insert_with(HashSet::new);
        if !p.insert(key.to_string()) { return; }
    }
    let tx = TX.get_or_init(|| {
        let (tx, rx) = mpsc::channel::<Request>();
        let spawned = std::thread::Builder::new().name("netease cover".to_string()).spawn(move || {
            for req in rx { work(req); }
        });
        if let Err(e) = spawned { log(&format!("covers: no thread for album covers ({e}); the wheel stays on the logo")); }
        tx
    });
    if tx.send(Request { key: key.to_string(), title: title.to_string(), artist: artist.to_string() }).is_err() {
        if let Ok(mut p) = PENDING.lock() { if let Some(p) = p.as_mut() { p.remove(key); } }
        log("covers: the cover thread is gone; the wheel stays on the logo");
    }
}

/// None: still working. Some(None): no cover. Some(Some(hash, pixels)): ready for icon::show_art.
pub fn poll(key: &str) -> Option<Option<(u64, Vec<u8>)>> {
    let r = RESULTS.lock().ok()?;
    r.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone())
}

fn work(req: Request) {
    let r = fetch(&req);
    if let Ok(mut p) = PENDING.lock() { if let Some(p) = p.as_mut() { p.remove(&req.key); } }
    match r {
        Ok(cover) => {
            if let Ok(mut all) = RESULTS.lock() {
                if all.len() >= 32 { all.remove(0); }
                let desc = match &cover {
                    Some((h, px)) => format!("{h:#x}, {} bytes", px.len()),
                    None => "no picture".to_string(),
                };
                log(&format!("covers: {} / {} -> {desc}", req.title, req.artist));
                all.push((req.key, cover));
            }
        }
        Err(e) => log(&format!("covers: {} / {}: {e}", req.title, req.artist)),
    }
}

fn fetch(req: &Request) -> Result<Option<(u64, Vec<u8>)>, String> {
    let q = format!("{} {}", req.title, req.artist);
    let path = format!("/api/search/get/web?csrf_token=&s={}&type=1&offset=0&total=true&limit=5", enc(&q));
    let body = unsafe { http_get("music.163.com", &path, 1 << 20) }?;
    let v: Value = serde_json::from_slice(&body).map_err(|e| format!("search JSON: {e}"))?;
    let songs = v["result"]["songs"].as_array().ok_or("search: no songs array")?;
    let song = pick_song(songs, &req.title, &req.artist).ok_or("search: no matching song")?;
    let id = song["id"].as_u64().ok_or("search: song without an id")?;
    let path = format!("/api/song/detail/?id={id}&ids=%5B{id}%5D");
    let body = unsafe { http_get("music.163.com", &path, 2 << 20) }?;
    let v: Value = serde_json::from_slice(&body).map_err(|e| format!("detail JSON: {e}"))?;
    let pic = v["songs"][0]["album"]["picUrl"].as_str()
        .or_else(|| v["songs"][0]["al"]["picUrl"].as_str())
        .unwrap_or("");
    if pic.is_empty() { return Ok(None); }
    let (host, path) = split_url(pic)?;
    let bytes = unsafe { http_get(&host, &path, 16 << 20) }?;
    let px = crate::art::decode_icon(&bytes).map_err(|e| format!("cover decode: {e}"))?
        .ok_or("cover: not a usable picture")?;
    let h = crate::art::hash_pixels(&px);
    Ok(Some((h, px)))
}

fn pick_song<'a>(songs: &'a [Value], title: &str, artist: &str) -> Option<&'a Value> {
    let wt = norm(title);
    let wa = norm(artist);
    let mut title_only = None;
    for s in songs {
        let name = s["name"].as_str().unwrap_or("");
        let artists: Vec<String> = s["artists"].as_array().map(|a| a.iter()
            .filter_map(|x| x["name"].as_str().map(norm)).collect()).unwrap_or_default();
        let title_ok = !wt.is_empty() && (norm(name) == wt || norm(name).contains(&wt) || wt.contains(&norm(name)));
        if !title_ok { continue; }
        let artist_ok = wa.is_empty() || artists.iter().any(|a| !a.is_empty() && (a.contains(&wa) || wa.contains(a)));
        if artist_ok { return Some(s); }
        if title_only.is_none() { title_only = Some(s); }
    }
    // Same title, another artist: better than no cover, but never a song with a different title.
    title_only
}

fn norm(s: &str) -> String {
    s.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect()
}

fn enc(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 3);
    for b in s.as_bytes() {
        match *b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(*b as char),
            _ => { let _ = write!(out, "%{b:02X}"); }
        }
    }
    out
}

fn split_url(url: &str) -> Result<(String, String), String> {
    let rest = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://"))
        .ok_or_else(|| format!("cover URL is not http(s): {url}"))?;
    let (host, path) = rest.split_once('/').ok_or_else(|| format!("cover URL has no path: {url}"))?;
    if host.is_empty() { return Err(format!("cover URL has no host: {url}")); }
    Ok((host.to_string(), format!("/{path}")))
}

/// HTTPS GET through WinHTTP with the headers NetEase's API expects. 200 only, at most `max` bytes.
unsafe fn http_get(host: &str, path: &str, max: usize) -> Result<Vec<u8>, String> {
    use windows::core::{HSTRING, PCWSTR};
    use windows::Win32::Networking::WinHttp::*;
    struct H(*mut core::ffi::c_void);
    impl Drop for H {
        fn drop(&mut self) { if !self.0.is_null() { unsafe { let _ = WinHttpCloseHandle(self.0); } } }
    }
    let err = |what: &str| format!("{what} failed ({})", windows::core::Error::from_thread());
    let s = H(WinHttpOpen(&HSTRING::from("vi_radio/1.0"), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
                          PCWSTR::null(), PCWSTR::null(), 0));
    if s.0.is_null() { return Err(err("WinHttpOpen")); }
    let _ = WinHttpSetTimeouts(s.0, 10_000, 10_000, 10_000, 20_000);
    let c = H(WinHttpConnect(s.0, &HSTRING::from(host), INTERNET_DEFAULT_HTTPS_PORT, 0));
    if c.0.is_null() { return Err(err("WinHttpConnect")); }
    let r = H(WinHttpOpenRequest(c.0, &HSTRING::from("GET"), &HSTRING::from(path), PCWSTR::null(), PCWSTR::null(),
                                 std::ptr::null(), WINHTTP_FLAG_SECURE));
    if r.0.is_null() { return Err(err("WinHttpOpenRequest")); }
    let headers: Vec<u16> = "Accept: application/json, image/*\r\nUser-Agent: Mozilla/5.0 (Windows NT 10.0; Win64; x64) vi_radio/1.0\r\nReferer: https://music.163.com/\r\n"
        .encode_utf16().collect();
    WinHttpSendRequest(r.0, Some(&headers), None, 0, 0, 0).map_err(|e| format!("request to {host}: {e}"))?;
    WinHttpReceiveResponse(r.0, std::ptr::null_mut()).map_err(|e| format!("response from {host}: {e}"))?;
    let mut status: u32 = 0;
    let mut len = 4u32;
    WinHttpQueryHeaders(r.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, PCWSTR::null(),
                        Some(&mut status as *mut u32 as *mut core::ffi::c_void), &mut len, std::ptr::null_mut())
        .map_err(|e| format!("status from {host}: {e}"))?;
    if status != 200 { return Err(format!("{host} answered HTTP {status}")); }
    let mut out = Vec::new();
    let mut buf = vec![0u8; 64 << 10];
    loop {
        if crate::QUIT.load(std::sync::atomic::Ordering::SeqCst) { return Err("stopping".into()); }
        let mut n = 0u32;
        WinHttpReadData(r.0, buf.as_mut_ptr() as *mut core::ffi::c_void, buf.len() as u32, &mut n)
            .map_err(|e| format!("reading from {host}: {e}"))?;
        if n == 0 { break; }
        out.extend_from_slice(&buf[..n as usize]);
        if out.len() > max { return Err(format!("{host} sent more than {max} bytes")); }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Live check: VI_COVER_OUT=<file> cargo test --lib covers::live -- --ignored --nocapture
    #[test]
    #[ignore]
    fn live_cover() {
        use windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager as Manager;
        let mgr = Manager::RequestAsync().unwrap().join().unwrap();
        let sessions = mgr.GetSessions().unwrap();
        for i in 0..sessions.Size().unwrap() {
            let s = sessions.GetAt(i).unwrap();
            if !crate::is_our_app(&s.SourceAppUserModelId().unwrap().to_string()) { continue; }
            let p = s.TryGetMediaPropertiesAsync().unwrap().join().unwrap();
            let (title, artist) = (p.Title().unwrap().to_string(), p.Artist().unwrap().to_string());
            println!("{title} / {artist}");
            match fetch(&Request { key: "live".into(), title: title.clone(), artist: artist.clone() }) {
                Ok(Some((h, px))) => {
                    println!("cover {h:#x}, {} bytes", px.len());
                    if let Ok(out) = std::env::var("VI_COVER_OUT") { std::fs::write(out, px).unwrap(); }
                }
                Ok(None) => println!("no cover"),
                Err(e) => println!("error: {e}"),
            }
            return;
        }
        println!("NetEase not running");
    }

    #[test]
    fn url_encoding_keeps_unreserved() {
        assert_eq!(enc("a b/中文"), "a%20b%2F%E4%B8%AD%E6%96%87");
    }

    #[test]
    fn splits_urls() {
        assert_eq!(split_url("https://p2.music.126.net/a/b.jpg").unwrap(), ("p2.music.126.net".into(), "/a/b.jpg".into()));
        assert!(split_url("file:///x").is_err());
    }

    #[test]
    fn picks_the_exact_song() {
        let v: Value = serde_json::from_str(r#"{"result":{"songs":[
            {"id":1,"name":"Other","artists":[{"name":"X"}]},
            {"id":2,"name":"SEQUÊNCIA MALÉFICA 1.0","artists":[{"name":"RXPOSO99"},{"name":"Mc Delux"}]}
        ]}}"#).unwrap();
        let s = pick_song(v["result"]["songs"].as_array().unwrap(), "SEQUÊNCIA MALÉFICA 1.0", "RXPOSO99").unwrap();
        assert_eq!(s["id"], 2);
    }
}