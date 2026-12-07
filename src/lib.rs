use std::{
    cell::RefCell,
    path::{Path, PathBuf},
    rc::Rc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use argon2::{Algorithm, Argon2, Params, Version};
use base64::{
    alphabet,
    engine::{self, GeneralPurpose, GeneralPurposeConfig},
    Engine,
};
use chacha20poly1305::{
    aead::{Aead, Payload},
    ChaCha20Poly1305, Key, Nonce,
};
use hmac::Hmac;
use serde::{Deserialize, Serialize};
use sha1::Sha1;
use sha2::{Sha256, Sha512};
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};
use zeroize::Zeroizing;

slint::include_modules!();

// =====================================================================
//  Kiểm tra cập nhật (chỉ chạy khi người dùng bấm nút; KHÔNG tự cài, KHÔNG gửi dữ liệu 2FA)
// =====================================================================
const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
const REPO_URL: &str = env!("CARGO_PKG_REPOSITORY");

fn parse_ver(v: &str) -> Option<(u64, u64, u64)> {
    let core = v.trim().trim_start_matches('v').split(|c| c == '-' || c == '+').next()?;
    let mut it = core.split('.');
    Some((
        it.next()?.parse().ok()?,
        it.next()?.parse().ok()?,
        it.next()?.parse().ok()?,
    ))
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn check_update() -> (String, String) {
    let repo = REPO_URL.trim_end_matches('/').trim_end_matches(".git");
    let slug = match repo.strip_prefix("https://github.com/") {
        Some(s) if !s.contains("yourname") => s,
        _ => return ("Chưa cấu hình kho mã nguồn GitHub của ứng dụng.".into(), String::new()),
    };
    let api = format!("https://api.github.com/repos/{slug}/releases/latest");
    let body: serde_json::Value = match ureq::get(&api)
        .set("User-Agent", "authenticator-update-check")
        .set("Accept", "application/vnd.github+json")
        .timeout(Duration::from_secs(10))
        .call()
    {
        Ok(r) => match r.into_json() {
            Ok(v) => v,
            Err(_) => return ("Phản hồi từ GitHub không hợp lệ.".into(), String::new()),
        },
        Err(_) => return ("Không kết nối được tới GitHub.".into(), String::new()),
    };
    let tag = body["tag_name"].as_str().unwrap_or("");
    let url = body["html_url"].as_str().unwrap_or("");
    match (parse_ver(tag), parse_ver(APP_VERSION)) {
        (Some(l), Some(c)) if l > c => (
            format!("Có phiên bản mới {tag} (hiện tại {APP_VERSION}). Hãy tải về và đối chiếu SHA256 trước khi cài."),
            url.to_string(),
        ),
        (Some(_), Some(_)) => (format!("Bạn đang dùng bản mới nhất ({APP_VERSION})."), String::new()),
        _ => ("Không đọc được thông tin phiên bản.".into(), String::new()),
    }
}

// =====================================================================
//  Dữ liệu tài khoản
// =====================================================================
fn default_algo() -> String {
    "SHA1".into()
}

#[derive(Serialize, Deserialize, Clone)]
struct Stored {
    issuer: String,
    name: String,
    secret: String, // base32
    digits: u32,
    period: u64,
    #[serde(default = "default_algo")]
    algo: String,
}

// =====================================================================
//  TOTP (RFC 6238) - SHA1 / SHA256 / SHA512
// =====================================================================
fn clean_secret(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_whitespace() && *c != '-' && *c != '=')
        .collect::<String>()
        .to_uppercase()
}

fn totp(secret: &str, algo: &str, digits: u32, period: u64, now: u64) -> Option<String> {
    use hmac::Mac;
    if period == 0 || digits == 0 || digits > 9 {
        return None;
    }
    let key = base32::decode(
        base32::Alphabet::Rfc4648 { padding: false },
        &clean_secret(secret),
    )?;
    if key.is_empty() {
        return None;
    }
    let counter = (now / period).to_be_bytes();
    let h: Vec<u8> = match algo {
        "SHA256" => {
            let mut m = Hmac::<Sha256>::new_from_slice(&key).ok()?;
            m.update(&counter);
            m.finalize().into_bytes().to_vec()
        }
        "SHA512" => {
            let mut m = Hmac::<Sha512>::new_from_slice(&key).ok()?;
            m.update(&counter);
            m.finalize().into_bytes().to_vec()
        }
        _ => {
            let mut m = Hmac::<Sha1>::new_from_slice(&key).ok()?;
            m.update(&counter);
            m.finalize().into_bytes().to_vec()
        }
    };
    let o = (h[h.len() - 1] & 0x0f) as usize;
    let bin = u32::from_be_bytes([h[o] & 0x7f, h[o + 1], h[o + 2], h[o + 3]]);
    let code = bin % 10u32.pow(digits);
    Some(format!("{:0width$}", code, width = digits as usize))
}

fn validate(s: Stored) -> Result<Stored, String> {
    if totp(&s.secret, &s.algo, s.digits, s.period, 0).is_none() {
        return Err("Secret key không hợp lệ (phải là chuỗi Base32).".into());
    }
    Ok(s)
}

fn split_label(label: &str) -> (String, String) {
    match label.split_once(':') {
        Some((i, a)) => (i.trim().to_string(), a.trim().to_string()),
        None => (String::new(), label.trim().to_string()),
    }
}

// =====================================================================
//  Nhập: secret thô / otpauth:// / otpauth-migration://
// =====================================================================
fn from_raw(name: &str, secret: &str) -> Result<Stored, String> {
    let (issuer, mut account) = split_label(name);
    if account.is_empty() && issuer.is_empty() {
        account = "Tài khoản".into();
    }
    validate(Stored {
        issuer,
        name: account,
        secret: clean_secret(secret),
        digits: 6,
        period: 30,
        algo: "SHA1".into(),
    })
}

fn parse_otpauth(uri: &str) -> Result<Stored, String> {
    let u = url::Url::parse(uri).map_err(|_| "Liên kết không hợp lệ.".to_string())?;
    if u.host_str() == Some("hotp") {
        return Err("Mã HOTP (theo bộ đếm) chưa được hỗ trợ.".into());
    }
    let label = percent_encoding::percent_decode_str(u.path().trim_start_matches('/'))
        .decode_utf8_lossy()
        .to_string();
    let (mut issuer, name) = split_label(&label);
    let (mut secret, mut digits, mut period, mut algo) =
        (String::new(), 6u32, 30u64, "SHA1".to_string());
    for (k, v) in u.query_pairs() {
        match k.as_ref() {
            "secret" => secret = v.to_string(),
            "issuer" => issuer = v.to_string(),
            "digits" => digits = v.parse().unwrap_or(6),
            "period" => period = v.parse().unwrap_or(30),
            "algorithm" => algo = v.to_uppercase(),
            _ => {}
        }
    }
    if !matches!(algo.as_str(), "SHA1" | "SHA256" | "SHA512") {
        return Err("Thuật toán không được hỗ trợ.".into());
    }
    validate(Stored { issuer, name, secret: clean_secret(&secret), digits, period, algo })
}

// ---- protobuf tối giản cho định dạng xuất của Google Authenticator ----
enum Val<'a> {
    Varint(u64),
    Bytes(&'a [u8]),
    Skip,
}

struct Reader<'a> {
    b: &'a [u8],
    i: usize,
}

impl<'a> Reader<'a> {
    fn varint(&mut self) -> Option<u64> {
        let (mut v, mut shift) = (0u64, 0u32);
        loop {
            let byte = *self.b.get(self.i)?;
            self.i += 1;
            v |= ((byte & 0x7f) as u64) << shift;
            if byte & 0x80 == 0 {
                return Some(v);
            }
            shift += 7;
            if shift > 63 {
                return None;
            }
        }
    }

    fn read(&mut self) -> Option<(u32, Val<'a>)> {
        let tag = self.varint()?;
        let num = (tag >> 3) as u32;
        match tag & 7 {
            0 => Some((num, Val::Varint(self.varint()?))),
            1 | 5 => {
                self.i += if tag & 7 == 1 { 8 } else { 4 };
                if self.i > self.b.len() {
                    None
                } else {
                    Some((num, Val::Skip))
                }
            }
            2 => {
                let n = self.varint()? as usize;
                let end = self.i.checked_add(n)?;
                let s = self.b.get(self.i..end)?;
                self.i = end;
                Some((num, Val::Bytes(s)))
            }
            _ => None,
        }
    }
}

fn parse_params(b: &[u8]) -> Option<Stored> {
    let mut r = Reader { b, i: 0 };
    let (mut secret, mut name, mut issuer) = (Vec::new(), String::new(), String::new());
    let (mut algo, mut digits, mut typ) = (0u64, 0u64, 0u64);
    while r.i < r.b.len() {
        match r.read()? {
            (1, Val::Bytes(v)) => secret = v.to_vec(),
            (2, Val::Bytes(v)) => name = String::from_utf8_lossy(v).into_owned(),
            (3, Val::Bytes(v)) => issuer = String::from_utf8_lossy(v).into_owned(),
            (4, Val::Varint(v)) => algo = v,
            (5, Val::Varint(v)) => digits = v,
            (6, Val::Varint(v)) => typ = v,
            _ => {}
        }
    }
    if typ == 1 || secret.is_empty() {
        return None; // HOTP hoặc rỗng
    }
    let algo = match algo {
        0 | 1 => "SHA1",
        2 => "SHA256",
        3 => "SHA512",
        _ => return None, // MD5...
    };
    if issuer.is_empty() {
        let split = name
            .split_once(':')
            .map(|(i, a)| (i.trim().to_string(), a.trim().to_string()));
        if let Some((i, a)) = split {
            issuer = i;
            name = a;
        }
    }
    Some(Stored {
        issuer,
        name,
        secret: base32::encode(base32::Alphabet::Rfc4648 { padding: false }, &secret),
        digits: if digits == 2 { 8 } else { 6 },
        period: 30,
        algo: algo.into(),
    })
}

const LENIENT_B64: GeneralPurpose = GeneralPurpose::new(
    &alphabet::STANDARD,
    GeneralPurposeConfig::new()
        .with_decode_padding_mode(engine::DecodePaddingMode::Indifferent)
        .with_decode_allow_trailing_bits(true),
);

fn parse_migration(link: &str) -> Result<(Vec<Stored>, usize), String> {
    let q = link.split_once('?').map(|x| x.1).unwrap_or("");
    let data = q
        .split('&')
        .find_map(|kv| kv.strip_prefix("data="))
        .ok_or("Liên kết thiếu tham số data.")?;
    let data = percent_encoding::percent_decode_str(data)
        .decode_utf8_lossy()
        .replace(' ', "+")
        .replace('-', "+")
        .replace('_', "/");
    let bytes = LENIENT_B64
        .decode(data.as_bytes())
        .map_err(|_| "Dữ liệu base64 trong liên kết không hợp lệ.".to_string())?;

    let mut r = Reader { b: &bytes, i: 0 };
    let (mut out, mut skipped) = (Vec::new(), 0usize);
    while r.i < r.b.len() {
        let (num, val) = r.read().ok_or("Dữ liệu xuất không đúng định dạng.")?;
        if let (1, Val::Bytes(b)) = (num, val) {
            match parse_params(b).and_then(|s| validate(s).ok()) {
                Some(s) => out.push(s),
                None => skipped += 1,
            }
        }
    }
    if out.is_empty() {
        return Err("Không có mã TOTP nào được hỗ trợ trong liên kết này.".into());
    }
    Ok((out, skipped))
}

fn import_links(input: &str) -> Result<(Vec<Stored>, usize), String> {
    let (mut list, mut skipped, mut last_err) = (Vec::new(), 0usize, None);
    for tok in input
        .split_whitespace()
        .filter(|t| t.to_lowercase().starts_with("otpauth"))
    {
        let r = if tok.to_lowercase().starts_with("otpauth-migration://") {
            parse_migration(tok)
        } else {
            parse_otpauth(tok).map(|s| (vec![s], 0))
        };
        match r {
            Ok((l, s)) => {
                list.extend(l);
                skipped += s;
            }
            Err(e) => last_err = Some(e),
        }
    }
    if list.is_empty() {
        Err(last_err.unwrap_or_else(|| "Không tìm thấy liên kết otpauth hợp lệ.".into()))
    } else {
        Ok((list, skipped))
    }
}

fn import_text(name: &str, input: &str) -> Result<(Vec<Stored>, usize), String> {
    if input.to_lowercase().contains("otpauth") {
        import_links(input)
    } else {
        from_raw(name, input).map(|s| (vec![s], 0))
    }
}

// =====================================================================
//  Đọc mã QR từ ảnh (máy tính)
// =====================================================================
#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn decode_qr_file(path: &Path) -> Result<Vec<String>, String> {
    let img = image::open(path)
        .map_err(|e| format!("Không mở được ảnh: {e}"))?
        .to_luma8();
    let (w, h) = (img.width() as usize, img.height() as usize);
    let mut out = Vec::new();
    for scale in [1usize, 2, 3] {
        let (sw, sh) = (w / scale, h / scale);
        if sw < 60 || sh < 60 {
            break;
        }
        let mut prep = rqrr::PreparedImage::prepare_from_greyscale(sw, sh, |x, y| {
            img.get_pixel((x * scale) as u32, (y * scale) as u32).0[0]
        });
        for g in prep.detect_grids() {
            if let Ok((_, content)) = g.decode() {
                out.push(content);
            }
        }
        if !out.is_empty() {
            break;
        }
    }
    if out.is_empty() {
        Err("Không tìm thấy mã QR trong ảnh. Hãy dùng ảnh rõ nét, chứa đủ cả mã QR.".into())
    } else {
        Ok(out)
    }
}

// =====================================================================
//  Kho dữ liệu mã hóa: Argon2id + ChaCha20-Poly1305
//  Định dạng file: "A2FA" | ver(1) | m(4) | t(4) | p(4) | salt(16) | nonce(12) | ciphertext+tag
//  Toàn bộ phần header được dùng làm AAD nên không thể bị sửa mà không bị phát hiện.
// =====================================================================
const MAGIC: &[u8; 4] = b"A2FA";
const HEADER_LEN: usize = 4 + 1 + 4 + 4 + 4 + 16;
const M_COST: u32 = 32 * 1024; // KiB = 32 MiB
const T_COST: u32 = 3;
const P_COST: u32 = 1;

struct Session {
    key: Zeroizing<[u8; 32]>,
    header: Vec<u8>,
}

fn derive_key(pw: &str, salt: &[u8], m: u32, t: u32, p: u32) -> Option<Zeroizing<[u8; 32]>> {
    let params = Params::new(m, t, p, Some(32)).ok()?;
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut out = Zeroizing::new([0u8; 32]);
    argon.hash_password_into(pw.as_bytes(), salt, &mut *out).ok()?;
    Some(out)
}

fn new_session(pw: &str) -> Option<Session> {
    let mut salt = [0u8; 16];
    getrandom::getrandom(&mut salt).ok()?;
    let mut h = Vec::with_capacity(HEADER_LEN);
    h.extend_from_slice(MAGIC);
    h.push(1);
    h.extend_from_slice(&M_COST.to_be_bytes());
    h.extend_from_slice(&T_COST.to_be_bytes());
    h.extend_from_slice(&P_COST.to_be_bytes());
    h.extend_from_slice(&salt);
    let key = derive_key(pw, &salt, M_COST, T_COST, P_COST)?;
    Some(Session { key, header: h })
}

fn save_vault(file: &Path, s: &Session, list: &[Stored]) -> Option<()> {
    use chacha20poly1305::KeyInit;
    let plain = Zeroizing::new(serde_json::to_vec(list).ok()?);
    let cipher = ChaCha20Poly1305::new(Key::from_slice(&s.key[..]));
    let mut nonce = [0u8; 12];
    getrandom::getrandom(&mut nonce).ok()?;
    let ct = cipher
        .encrypt(Nonce::from_slice(&nonce), Payload { msg: &plain, aad: &s.header })
        .ok()?;
    let mut out = s.header.clone();
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&ct);
    let tmp = file.with_extension("tmp");
    std::fs::write(&tmp, &out).ok()?;
    // Giữ lại bản trước đó (vault.bak) để khôi phục nếu có sự cố
    if file.exists() {
        let _ = std::fs::copy(file, file.with_extension("bak"));
    }
    std::fs::rename(&tmp, file).ok()?;
    Some(())
}

fn open_vault(file: &Path, pw: &str) -> Option<(Session, Vec<Stored>)> {
    use chacha20poly1305::KeyInit;
    let data = std::fs::read(file).ok()?;
    if data.len() < HEADER_LEN + 12 + 16 || &data[..4] != MAGIC || data[4] != 1 {
        return None;
    }
    let m = u32::from_be_bytes(data[5..9].try_into().ok()?);
    let t = u32::from_be_bytes(data[9..13].try_into().ok()?);
    let p = u32::from_be_bytes(data[13..17].try_into().ok()?);
    if m > 256 * 1024 || t > 10 || p > 4 {
        return None; // chống header bị sửa để gây tốn tài nguyên
    }
    let salt = &data[17..33];
    let header = data[..HEADER_LEN].to_vec();
    let nonce = &data[HEADER_LEN..HEADER_LEN + 12];
    let ct = &data[HEADER_LEN + 12..];
    let key = derive_key(pw, salt, m, t, p)?;
    let cipher = ChaCha20Poly1305::new(Key::from_slice(&key[..]));
    let plain = Zeroizing::new(
        cipher
            .decrypt(Nonce::from_slice(nonce), Payload { msg: ct, aad: &header })
            .ok()?,
    );
    let list: Vec<Stored> = serde_json::from_slice(&plain).ok()?;
    Some((Session { key, header }, list))
}

// =====================================================================
//  Chặn chụp / quay màn hình
// =====================================================================
#[cfg(windows)]
fn protect_window(ui: &MainWindow) -> bool {
    if cfg!(feature = "allow-capture") {
        return false; // chỉ dùng khi chụp ảnh giới thiệu
    }
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    #[link(name = "user32")]
    extern "system" {
        fn SetWindowDisplayAffinity(hwnd: *mut core::ffi::c_void, affinity: u32) -> i32;
    }
    const WDA_MONITOR: u32 = 0x1; // ảnh chụp/quay chỉ thấy màu đen
    let handle = ui.window().window_handle();
    match handle.window_handle() {
        Ok(h) => match h.as_raw() {
            RawWindowHandle::Win32(w) => unsafe {
                SetWindowDisplayAffinity(w.hwnd.get() as *mut core::ffi::c_void, WDA_MONITOR) != 0
            },
            _ => false,
        },
        Err(_) => false,
    }
}

/// Android: đặt FLAG_SECURE cho cửa sổ -> hệ điều hành (SurfaceFlinger) tự vẽ đen
/// trong ảnh chụp, quay màn hình, chiếu màn hình và ảnh xem trước ở Recents.
#[cfg(target_os = "android")]
fn set_secure(app: &slint::android::AndroidApp) {
    use jni::{objects::{JObject, JValue}, JavaVM};
    const FLAG_SECURE: i32 = 0x2000;
    if cfg!(feature = "allow-capture") {
        return;
    }
    let result: Result<(), jni::errors::Error> = (|| unsafe {
        let vm = JavaVM::from_raw(app.vm_as_ptr() as *mut jni::sys::JavaVM)?;
        let mut env = vm.attach_current_thread()?;
        let activity = JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject);
        let window = env
            .call_method(&activity, "getWindow", "()Landroid/view/Window;", &[])?
            .l()?;
        env.call_method(&window, "addFlags", "(I)V", &[JValue::Int(FLAG_SECURE)])?;
        Ok(())
    })();
    if let Err(e) = result {
        eprintln!("FLAG_SECURE lỗi: {e}");
    }
}

// =====================================================================
//  Dữ liệu cho giao diện
// =====================================================================
fn arc_path(frac: f64) -> String {
    // Cung tròn (vòng) tâm (14,14), bán kính 12.5, bắt đầu ở 12 giờ, đi theo chiều kim đồng hồ.
    let f = frac.clamp(0.0, 0.9999);
    let a = f * std::f64::consts::TAU;
    let (cx, cy, r) = (14.0_f64, 14.0_f64, 12.5_f64);
    let x = cx + r * a.sin();
    let y = cy - r * a.cos();
    let large = if f > 0.5 { 1 } else { 0 };
    format!("M {cx} {} A {r} {r} 0 {large} 1 {x:.3} {y:.3}", cy - r)
}

fn build_rows(list: &[Stored]) -> Vec<Account> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs_f64();
    list.iter()
        .map(|s| {
            let period = s.period as f64;
            let remain = period - (now % period);
            let raw = totp(&s.secret, &s.algo, s.digits, s.period, now as u64)
                .unwrap_or_else(|| "------".into());
            let half = raw.len() / 2;
            Account {
                issuer: s.issuer.clone().into(),
                name: s.name.clone().into(),
                code: format!("{} {}", &raw[..half], &raw[half..]).into(),
                raw: raw.clone().into(),
                arc: arc_path(remain / period).into(),
                urgent: remain <= 5.0,
            }
        })
        .collect()
}

fn sync(model: &VecModel<Account>, list: &[Stored]) {
    let rows = build_rows(list);
    if rows.len() == model.row_count() {
        for (i, r) in rows.into_iter().enumerate() {
            model.set_row_data(i, r);
        }
    } else {
        model.set_vec(rows);
    }
}

fn res(ok: bool, m: impl Into<String>) -> ImportResult {
    ImportResult { ok, message: SharedString::from(m.into()) }
}

fn report(r: Result<usize, String>, skipped: usize) -> ImportResult {
    match r {
        Ok(0) => res(false, "Các tài khoản này đã có sẵn."),
        Ok(n) => {
            let mut m = format!("Đã thêm {n} tài khoản");
            if skipped > 0 {
                m += &format!(" (bỏ qua {skipped} mã không hỗ trợ)");
            }
            res(true, m)
        }
        Err(e) => res(false, e),
    }
}

struct AppState {
    accounts: Vec<Stored>,
    session: Option<Session>,
}

#[derive(Clone)]
struct Ctx {
    state: Rc<RefCell<AppState>>,
    model: Rc<VecModel<Account>>,
    vault: PathBuf,
}

impl Ctx {
    fn sync(&self) {
        sync(&self.model, &self.state.borrow().accounts);
    }

    fn commit(&self, new: Vec<Stored>) -> Result<usize, String> {
        let mut st = self.state.borrow_mut();
        if st.session.is_none() {
            return Err("Ứng dụng đang bị khóa.".into());
        }
        let mut added = 0;
        for n in new {
            let dup = st.accounts.iter().any(|a| {
                clean_secret(&a.secret) == clean_secret(&n.secret)
                    && a.name == n.name
                    && a.issuer == n.issuer
            });
            if !dup {
                st.accounts.push(n);
                added += 1;
            }
        }
        if added > 0 {
            save_vault(&self.vault, st.session.as_ref().unwrap(), &st.accounts)
                .ok_or("Không ghi được dữ liệu.")?;
        }
        drop(st);
        self.sync();
        Ok(added)
    }
}

pub fn run(data_dir: PathBuf) -> Result<(), slint::PlatformError> {
    let _ = std::fs::create_dir_all(&data_dir);
    let vault = data_dir.join("vault.bin");
    let legacy = data_dir.join("accounts.json"); // bản cũ, chưa mã hóa

    let ui = MainWindow::new()?;
    ui.set_first_run(!vault.exists());

    // Windows/macOS: bỏ thanh tiêu đề hệ điều hành (hiện tên ứng dụng + nút phóng to), dùng thanh kéo riêng.
    // Linux giữ khung gốc vì Wayland không cho ứng dụng tự di chuyển cửa sổ.
    #[cfg(any(windows, target_os = "macos"))]
    {
        ui.set_custom_frame(true);
        let weak = ui.as_weak();
        ui.on_move_window(move |dx, dy| {
            if let Some(ui) = weak.upgrade() {
                let w = ui.window();
                let p = w.position().to_logical(w.scale_factor());
                w.set_position(slint::LogicalPosition::new(p.x + dx, p.y + dy));
            }
        });
        let weak = ui.as_weak();
        ui.on_minimize_window(move || {
            if let Some(ui) = weak.upgrade() {
                ui.window().set_minimized(true);
            }
        });
        let weak = ui.as_weak();
        ui.on_close_window(move || {
            if let Some(ui) = weak.upgrade() {
                let _ = ui.hide();
            }
        });
    }
    ui.set_app_version(APP_VERSION.into());
    ui.set_data_path(vault.display().to_string().into());

    // Cập nhật: kiểm tra phiên bản + mở trang tải về
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        let weak = ui.as_weak();
        ui.on_check_update(move || {
            let weak = weak.clone();
            std::thread::spawn(move || {
                let (msg, url) = check_update();
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = weak.upgrade() {
                        ui.set_update_message(msg.into());
                        ui.set_update_url(url.into());
                    }
                });
            });
        });
        ui.on_open_url(|url| {
            if url.as_str().starts_with("https://github.com/") {
                let _ = open::that(url.as_str());
            }
        });
    }
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        let weak = ui.as_weak();
        ui.on_check_update(move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_update_message("Bản di động cập nhật qua cửa hàng ứng dụng / tệp cài đặt mới.".into());
            }
        });
        ui.on_open_url(|_| {});
    }

    let model = Rc::new(VecModel::from(Vec::<Account>::new()));
    ui.set_accounts(ModelRc::from(model.clone()));
    let ctx = Ctx {
        state: Rc::new(RefCell::new(AppState { accounts: vec![], session: None })),
        model,
        vault: vault.clone(),
    };

    // Cập nhật mã + vòng đếm ngược
    let timer = slint::Timer::default();
    {
        let ctx = ctx.clone();
        timer.start(slint::TimerMode::Repeated, Duration::from_millis(250), move || ctx.sync());
    }

    // Tạo mật khẩu / mở khóa
    {
        let ctx = ctx.clone();
        ui.on_submit_password(move |pw, pw2| -> SharedString {
            let pw = pw.as_str();
            let mut st = ctx.state.borrow_mut();
            if !ctx.vault.exists() {
                if pw.chars().count() < 8 {
                    return "Mật khẩu tối thiểu 8 ký tự.".into();
                }
                if pw != pw2.as_str() {
                    return "Hai mật khẩu không khớp.".into();
                }
                let old: Vec<Stored> = std::fs::read_to_string(&legacy)
                    .ok()
                    .and_then(|s| serde_json::from_str(&s).ok())
                    .unwrap_or_default();
                let Some(sess) = new_session(pw) else {
                    return "Không tạo được khóa mã hóa.".into();
                };
                if save_vault(&ctx.vault, &sess, &old).is_none() {
                    return "Không ghi được dữ liệu.".into();
                }
                let _ = std::fs::remove_file(&legacy); // xóa bản cũ chưa mã hóa
                st.accounts = old;
                st.session = Some(sess);
            } else {
                match open_vault(&ctx.vault, pw) {
                    Some((s, l)) => {
                        st.accounts = l;
                        st.session = Some(s);
                    }
                    None => return "Sai mật khẩu hoặc dữ liệu bị hỏng.".into(),
                }
            }
            drop(st);
            ctx.sync();
            "".into()
        });
    }

    // Khóa: xóa khóa + dữ liệu khỏi bộ nhớ
    {
        let ctx = ctx.clone();
        ui.on_lock_requested(move || {
            {
                let mut st = ctx.state.borrow_mut();
                st.accounts.clear();
                st.session = None; // Zeroizing xóa khóa
            }
            ctx.sync();
        });
    }

    // Thêm bằng văn bản (secret / otpauth:// / otpauth-migration://)
    {
        let ctx = ctx.clone();
        ui.on_add(move |name, key| match import_text(name.as_str(), key.as_str()) {
            Ok((list, skipped)) => report(ctx.commit(list), skipped),
            Err(e) => res(false, e),
        });
    }

    // Chọn ảnh chứa mã QR
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        let ctx = ctx.clone();
        ui.on_pick_image(move || {
            let Some(path) = rfd::FileDialog::new()
                .add_filter("Ảnh", &["png", "jpg", "jpeg", "bmp", "webp"])
                .pick_file()
            else {
                return res(false, "");
            };
            match decode_qr_file(&path) {
                Err(e) => res(false, e),
                Ok(texts) => {
                    let (mut all, mut skipped, mut err) = (Vec::new(), 0, None);
                    for t in texts.iter().filter(|t| t.to_lowercase().contains("otpauth")) {
                        match import_links(t) {
                            Ok((l, s)) => {
                                all.extend(l);
                                skipped += s;
                            }
                            Err(e) => err = Some(e),
                        }
                    }
                    if all.is_empty() {
                        res(false, err.unwrap_or_else(|| "Mã QR này không phải của ứng dụng xác thực.".into()))
                    } else {
                        report(ctx.commit(all), skipped)
                    }
                }
            }
        });
    }
    #[cfg(any(target_os = "android", target_os = "ios"))]
    ui.on_pick_image(|| {
        res(false, "Bản di động chưa hỗ trợ chọn ảnh. Hãy dán liên kết otpauth-migration://")
    });

    // Sửa tên tài khoản
    {
        let ctx = ctx.clone();
        ui.on_rename_account(move |i, issuer, name| {
            let i = i as usize;
            {
                let mut st = ctx.state.borrow_mut();
                if i >= st.accounts.len() || st.session.is_none() {
                    return;
                }
                st.accounts[i].issuer = issuer.trim().to_string();
                st.accounts[i].name = name.trim().to_string();
                save_vault(&ctx.vault, st.session.as_ref().unwrap(), &st.accounts);
            }
            ctx.sync();
        });
    }

    // Xóa tài khoản
    {
        let ctx = ctx.clone();
        ui.on_remove_account(move |i| {
            let i = i as usize;
            {
                let mut st = ctx.state.borrow_mut();
                if i >= st.accounts.len() || st.session.is_none() {
                    return;
                }
                st.accounts.remove(i);
                save_vault(&ctx.vault, st.session.as_ref().unwrap(), &st.accounts);
            }
            ctx.sync();
        });
    }

    // Windows: chặn chụp/quay màn hình (áp dụng lặp lại cho tới khi cửa sổ sẵn sàng)
    #[cfg(windows)]
    let _protect_timer = {
        let t = slint::Timer::default();
        let weak = ui.as_weak();
        t.start(slint::TimerMode::Repeated, Duration::from_secs(1), move || {
            if let Some(ui) = weak.upgrade() {
                protect_window(&ui);
            }
        });
        t
    };

    ui.run()
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: slint::android::AndroidApp) {
    slint::android::init(app.clone()).unwrap();
    set_secure(&app);
    let dir = app
        .internal_data_path()
        .unwrap_or_else(|| PathBuf::from("/data/local/tmp"));
    run(dir).unwrap();
}
