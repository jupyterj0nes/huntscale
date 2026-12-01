//! Where a program lives and what its name looks like.
//!
//! Two questions every hunt asks of a path, answered the same way in every
//! tool: which *family* of folder it is in ([`DirFamily`]: the system's own,
//! a program's, a user's, one anybody can write to, a share…), and what
//! *shape* its file name has ([`NameClass`]: a word, random letters, a
//! GUID…). Rarity is measured over families and shapes, not over literal
//! paths, so `C:\\Users\\bob\\AppData\\Local\\Temp\\a1b2.exe` and the same file
//! in another profile are the same thing to the test.
//!
//! Paths are compared in lower case, with `\\` in Windows paths and `/` in
//! Linux ones. A path that climbs (`..`) is in no family: nothing stock is
//! written that way, and `System32\\..\\..\\ProgramData` is not System32.
//!
//! The masks ([`mask_versions`], [`mask_sids`], [`mask_guids`],
//! [`mask_between`]) turn what changes from one machine or one update to the
//! next into a placeholder, so the same entry reads the same everywhere.

/// The system a row is of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(missing_docs)] // (each variant is named after what it is)
pub enum Os {
    Windows,
    Linux,
    Unknown,
}

/// Where an image lives. One enum for both systems so the rarity
/// coordinate is a single categorical; a Windows row never takes a Linux
/// family and vice versa.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[allow(missing_docs)] // (each variant is named after what it is)
pub enum DirFamily {
    // Windows
    System32,
    SysWow64,
    WindowsDir,
    /// Folders under `\Windows` that ordinary users can write to (Temp, Tasks, debug, tracing, spool\drivers\color, ...)
    WindowsWritable,
    ProgramFiles,
    ProgramData,
    UserAppData,
    UserLocalAppData,
    Temp,
    UserProfile,
    Public,
    Recycle,
    DriveRoot,
    Unc,
    // Linux
    UsrBin,
    UsrSbin,
    UsrLib,
    Bin,
    Sbin,
    Lib,
    Etc,
    Opt,
    UsrLocal,
    Var,
    Home,
    RootHome,
    Tmp,
    DevShm,
    VarTmp,
    Hidden,
    Run,
    Mnt,
    // both
    /// No folder at all: resolved through PATH or relative to the caller
    Bare,
    Other,
}

impl DirFamily {
    /// The family in a word, as it is written in `hunt_why`.
    pub fn label(self) -> &'static str {
        match self {
            DirFamily::System32 => "System32",
            DirFamily::SysWow64 => "SysWOW64",
            DirFamily::WindowsDir => "Windows",
            DirFamily::WindowsWritable => "user-writable Windows folder",
            DirFamily::ProgramFiles => "Program Files",
            DirFamily::ProgramData => "ProgramData",
            DirFamily::UserAppData => "AppData\\Roaming",
            DirFamily::UserLocalAppData => "AppData\\Local",
            DirFamily::Temp => "Temp",
            DirFamily::UserProfile => "user profile",
            DirFamily::Public => "Users\\Public",
            DirFamily::Recycle => "Recycle Bin",
            DirFamily::DriveRoot => "drive root",
            DirFamily::Unc => "network share",
            DirFamily::UsrBin => "/usr/bin",
            DirFamily::UsrSbin => "/usr/sbin",
            DirFamily::UsrLib => "/usr/lib",
            DirFamily::Bin => "/bin",
            DirFamily::Sbin => "/sbin",
            DirFamily::Lib => "/lib",
            DirFamily::Etc => "/etc",
            DirFamily::Opt => "/opt",
            DirFamily::UsrLocal => "/usr/local",
            DirFamily::Var => "/var",
            DirFamily::Home => "/home",
            DirFamily::RootHome => "/root",
            DirFamily::Tmp => "/tmp",
            DirFamily::DevShm => "/dev/shm",
            DirFamily::VarTmp => "/var/tmp",
            DirFamily::Hidden => "hidden directory",
            DirFamily::Run => "/run",
            DirFamily::Mnt => "mount point",
            DirFamily::Bare => "no path",
            DirFamily::Other => "other folder",
        }
    }

    /// Folders where the operating system or an installer puts binaries.
    pub fn is_system(self) -> bool {
        matches!(
            self,
            DirFamily::System32
                | DirFamily::SysWow64
                | DirFamily::WindowsDir
                | DirFamily::ProgramFiles
                | DirFamily::UsrBin
                | DirFamily::UsrSbin
                | DirFamily::UsrLib
                | DirFamily::Bin
                | DirFamily::Sbin
                | DirFamily::Lib
        )
    }

    /// Folders any user can write to without privileges.
    pub fn is_user_writable(self) -> bool {
        matches!(
            self,
            DirFamily::WindowsWritable
                | DirFamily::ProgramData
                | DirFamily::UserAppData
                | DirFamily::UserLocalAppData
                | DirFamily::Temp
                | DirFamily::UserProfile
                | DirFamily::Public
                | DirFamily::Recycle
                | DirFamily::Home
                | DirFamily::Tmp
                | DirFamily::DevShm
                | DirFamily::VarTmp
                | DirFamily::Hidden
                | DirFamily::Run
        )
    }

    /// Scratch folders: nothing legitimate persists from them.
    pub fn is_scratch(self) -> bool {
        matches!(
            self,
            DirFamily::Temp | DirFamily::WindowsWritable | DirFamily::Public | DirFamily::Recycle | DirFamily::Tmp | DirFamily::DevShm | DirFamily::VarTmp
        )
    }
}

/// Shape of a file name, without its extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[allow(missing_docs)] // (each variant is named after what it is)
pub enum NameClass {
    /// Letters only (plus `-`, `_`, space, `.`)
    Alpha,
    /// Letters with some digits (`msedge2`, `ie4uinit`)
    AlphaDigits,
    /// Half or more of the characters are digits
    DigitHeavy,
    /// Eight or more hexadecimal characters with at least one digit
    HexLike,
    /// One or two characters
    Tiny,
    /// Non-ASCII or unusual punctuation
    Odd,
    /// Nothing to classify
    Empty,
}

impl NameClass {
    /// The shape in a word, as it is written in `hunt_why`.
    pub fn label(self) -> &'static str {
        match self {
            NameClass::Alpha => "plain name",
            NameClass::AlphaDigits => "name with digits",
            NameClass::DigitHeavy => "mostly digits",
            NameClass::HexLike => "hex-like name",
            NameClass::Tiny => "one or two characters",
            NameClass::Odd => "unusual characters",
            NameClass::Empty => "no name",
        }
    }
}

/// Expand the environment variables an autostart value may carry, lowercase,
/// backslashes only. `C:` stands for every system drive.
pub fn expand_windows_path(p: &str) -> String {
    let mut s = p.trim().trim_matches(|c| c == '"' || c == '\'').replace('/', "\\").to_lowercase();
    if let Some(r) = s.strip_prefix("\\??\\") {
        s = r.to_string();
    } else if let Some(r) = s.strip_prefix("\\\\?\\") {
        s = r.to_string();
    }
    if let Some(r) = s.strip_prefix("\\systemroot\\") {
        s = format!("c:\\windows\\{r}");
    } else if let Some(r) = s.strip_prefix("systemroot\\") {
        s = format!("c:\\windows\\{r}");
    } else if let Some(r) = s.strip_prefix("system32\\") {
        s = format!("c:\\windows\\system32\\{r}");
    }
    const VARS: &[(&str, &str)] = &[
        ("%systemroot%", "c:\\windows"),
        ("%windir%", "c:\\windows"),
        ("%systemdrive%", "c:"),
        ("%programfiles(x86)%", "c:\\program files (x86)"),
        ("%programfiles%", "c:\\program files"),
        ("%programw6432%", "c:\\program files"),
        ("%commonprogramfiles(x86)%", "c:\\program files (x86)\\common files"),
        ("%commonprogramfiles%", "c:\\program files\\common files"),
        ("%programdata%", "c:\\programdata"),
        ("%allusersprofile%", "c:\\programdata"),
        ("%public%", "c:\\users\\public"),
        ("%appdata%", "c:\\users\\<user>\\appdata\\roaming"),
        ("%localappdata%", "c:\\users\\<user>\\appdata\\local"),
        ("%temp%", "c:\\users\\<user>\\appdata\\local\\temp"),
        ("%tmp%", "c:\\users\\<user>\\appdata\\local\\temp"),
        ("%userprofile%", "c:\\users\\<user>"),
        ("%homepath%", "\\users\\<user>"),
        ("%homedrive%", "c:"),
    ];
    for (var, val) in VARS {
        if s.contains(var) {
            s = s.replace(var, val);
        }
    }
    s
}

const WINDOWS_WRITABLE: &[&str] = &[
    "\\windows\\temp\\",
    "\\windows\\tasks\\",
    "\\windows\\debug\\",
    "\\windows\\tracing\\",
    "\\windows\\fonts\\",
    "\\windows\\pla\\",
    "\\windows\\registration\\crmlog\\",
    "\\windows\\system32\\tasks\\",
    "\\windows\\syswow64\\tasks\\",
    "\\windows\\system32\\spool\\drivers\\color\\",
    "\\windows\\system32\\spool\\printers\\",
    "\\windows\\system32\\microsoft\\crypto\\rsa\\machinekeys\\",
    "\\windows\\system32\\config\\systemprofile\\",
    "\\windows\\syswow64\\config\\systemprofile\\",
    "\\windows\\system32\\fxstmp\\",
    "\\windows\\syswow64\\fxstmp\\",
    "\\windows\\system32\\com\\dmp\\",
    "\\windows\\servicing\\packages\\",
    "\\windows\\servicing\\sessions\\",
];

/// Folder family of an expanded, lowercase Windows path.
pub fn windows_family(path: &str) -> DirFamily {
    let p = path;
    if p.is_empty() {
        return DirFamily::Bare;
    }
    // `C:\Windows\System32\..\..\ProgramData\x.exe` is not in System32: a path that
    // climbs is in no family (nothing stock is written that way)
    if p.split(['\\', '/']).any(|c| c == "..") {
        return DirFamily::Other;
    }
    if p.starts_with("\\\\") {
        return DirFamily::Unc;
    }
    let has_drive = p.len() >= 3 && p.as_bytes()[1] == b':' && p.as_bytes()[2] == b'\\';
    let rest = if has_drive {
        &p[2..]
    } else if p.starts_with('\\') {
        p
    } else {
        return if p.contains('\\') { DirFamily::Other } else { DirFamily::Bare };
    };
    for w in WINDOWS_WRITABLE {
        if rest.starts_with(w) {
            return DirFamily::WindowsWritable;
        }
    }
    if rest.starts_with("\\windows\\system32\\") {
        return DirFamily::System32;
    }
    if rest.starts_with("\\windows\\syswow64\\") {
        return DirFamily::SysWow64;
    }
    if rest.starts_with("\\windows\\") || rest.starts_with("\\winnt\\") {
        return DirFamily::WindowsDir;
    }
    if rest.starts_with("\\program files\\") || rest.starts_with("\\program files (x86)\\") {
        return DirFamily::ProgramFiles;
    }
    if rest.starts_with("\\programdata\\") {
        return DirFamily::ProgramData;
    }
    if rest.starts_with("\\$recycle.bin\\") || rest.starts_with("\\recycler\\") || rest.starts_with("\\recycled\\") {
        return DirFamily::Recycle;
    }
    if rest.starts_with("\\temp\\") || rest.starts_with("\\tmp\\") {
        return DirFamily::Temp;
    }
    if rest.starts_with("\\users\\public\\") {
        return DirFamily::Public;
    }
    for root in ["\\users\\", "\\documents and settings\\"] {
        if let Some(after_root) = rest.strip_prefix(root) {
            let Some(slash) = after_root.find('\\') else { return DirFamily::UserProfile };
            let inside = &after_root[slash..];
            if inside.starts_with("\\appdata\\local\\temp\\") || inside.starts_with("\\local settings\\temp\\") {
                return DirFamily::Temp;
            }
            if inside.starts_with("\\appdata\\roaming\\") || inside.starts_with("\\application data\\") {
                return DirFamily::UserAppData;
            }
            if inside.starts_with("\\appdata\\local\\") || inside.starts_with("\\appdata\\locallow\\") || inside.starts_with("\\local settings\\") {
                return DirFamily::UserLocalAppData;
            }
            return DirFamily::UserProfile;
        }
    }
    // `c:\file.exe`: nothing between the drive and the name
    if rest[1..].find('\\').is_none() {
        return DirFamily::DriveRoot;
    }
    DirFamily::Other
}

/// The last component of a path, split on any of `sep`.
pub fn file_name_of(path: &str, sep: &[char]) -> String {
    path.rsplit(sep).next().unwrap_or(path).to_string()
}

/// The extension of a file name, dot included (`.exe`); empty when it has none
/// or what follows the last dot is too long to be one.
pub fn ext_of(name: &str) -> String {
    match name.rfind('.') {
        Some(i) if i > 0 && i + 1 < name.len() && name.len() - i <= 6 => name[i..].to_string(),
        _ => String::new(),
    }
}

/// Shape of a file name (extension removed first).
pub fn classify_name(name: &str) -> NameClass {
    let stem = match name.rfind('.') {
        Some(i) if i > 0 => &name[..i],
        _ => name,
    };
    let stem = stem.trim();
    if stem.is_empty() {
        return NameClass::Empty;
    }
    let chars: Vec<char> = stem.chars().collect();
    if chars
        .iter()
        .any(|c| !c.is_ascii() || !(c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | ' ' | '.' | '+' | '(' | ')' | '@' | ',' | '~')))
    {
        return NameClass::Odd;
    }
    let alnum: Vec<char> = chars.iter().copied().filter(|c| c.is_ascii_alphanumeric()).collect();
    if alnum.len() <= 2 {
        return NameClass::Tiny;
    }
    let digits = alnum.iter().filter(|c| c.is_ascii_digit()).count();
    if alnum.len() >= 8 && digits > 0 && alnum.iter().all(|c| c.is_ascii_hexdigit()) {
        return NameClass::HexLike;
    }
    if digits * 2 >= alnum.len() {
        return NameClass::DigitHeavy;
    }
    if digits > 0 {
        return NameClass::AlphaDigits;
    }
    NameClass::Alpha
}

/// Folder family of a Linux path.
pub fn linux_family(path: &str) -> DirFamily {
    let p = path;
    if p.is_empty() {
        return DirFamily::Bare;
    }
    // `/usr/bin/../../tmp/x` is not in /usr/bin: a path that climbs is in no family
    if p.split('/').any(|c| c == "..") {
        return DirFamily::Other;
    }
    if !p.starts_with('/') {
        return if p.contains('/') { DirFamily::Other } else { DirFamily::Bare };
    }
    let system = [
        ("/usr/bin/", DirFamily::UsrBin),
        ("/usr/sbin/", DirFamily::UsrSbin),
        ("/usr/lib/", DirFamily::UsrLib),
        ("/usr/lib64/", DirFamily::UsrLib),
        ("/usr/lib32/", DirFamily::UsrLib),
        ("/usr/libexec/", DirFamily::UsrLib),
        ("/usr/share/", DirFamily::UsrLib),
        ("/bin/", DirFamily::Bin),
        ("/sbin/", DirFamily::Sbin),
        ("/lib/", DirFamily::Lib),
        ("/lib64/", DirFamily::Lib),
        ("/lib32/", DirFamily::Lib),
    ];
    for (prefix, fam) in system {
        if p.starts_with(prefix) {
            return fam;
        }
    }
    let scratch = [
        ("/tmp/", DirFamily::Tmp),
        ("/dev/shm/", DirFamily::DevShm),
        ("/var/tmp/", DirFamily::VarTmp),
        ("/run/", DirFamily::Run),
        ("/var/run/", DirFamily::Run),
    ];
    for (prefix, fam) in scratch {
        if p.starts_with(prefix) {
            return fam;
        }
    }
    // a hidden folder anywhere outside the system tree
    let dir = match p.rfind('/') {
        Some(i) => &p[..i],
        None => p,
    };
    if dir.split('/').any(|c| c.len() > 1 && c.starts_with('.')) {
        return DirFamily::Hidden;
    }
    let rest = [
        ("/usr/local/", DirFamily::UsrLocal),
        ("/etc/", DirFamily::Etc),
        ("/opt/", DirFamily::Opt),
        ("/var/", DirFamily::Var),
        ("/home/", DirFamily::Home),
        ("/root/", DirFamily::RootHome),
        ("/mnt/", DirFamily::Mnt),
        ("/media/", DirFamily::Mnt),
        ("/srv/", DirFamily::Var),
    ];
    for (prefix, fam) in rest {
        if p.starts_with(prefix) {
            return fam;
        }
    }
    DirFamily::Other
}

/// `\platform\4.18.26100.4-0\` and `\16.0\` become `\<ver>\`: the same
/// entry across updates. A folder is a version when it is digits, dots and
/// dashes with at least one dot, starting with a digit.
pub fn mask_versions(s: &str) -> String {
    s.split('\\')
        .map(|seg| {
            let version = seg.len() >= 3
                && seg.as_bytes()[0].is_ascii_digit()
                && seg.contains('.')
                && seg.chars().all(|c| c.is_ascii_digit() || c == '.' || c == '-');
            if version { "<ver>" } else { seg }
        })
        .collect::<Vec<_>>()
        .join("\\")
}

/// What follows every `prefix`, up to the next `stop`, becomes `with`:
/// `c:\users\bob\x` with the prefix `c:\users\` and the stop `\` is
/// `c:\users\<user>\x`. The same entry in another profile reads the same.
pub fn mask_between(s: &str, prefix: &str, stop: char, with: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find(prefix) {
        out.push_str(&rest[..i + prefix.len()]);
        let after = &rest[i + prefix.len()..];
        out.push_str(with);
        match after.find(stop) {
            Some(j) => rest = &after[j..],
            None => rest = "",
        }
    }
    out.push_str(rest);
    out
}

/// Every security identifier (`s-1-5-21-…`) becomes `<sid>`.
pub fn mask_sids(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find("s-1-5-21-") {
        out.push_str(&rest[..i]);
        let after = &rest[i..];
        let end = after.find(|c: char| !(c.is_ascii_digit() || c == '-' || c == 's')).unwrap_or(after.len());
        out.push_str("<sid>");
        rest = &after[end..];
    }
    out.push_str(rest);
    out
}

/// Every GUID (`{xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx}`, braces or not) becomes `<guid>`.
pub fn mask_guids(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'{' && i + 38 <= b.len() && b[i + 37] == b'}' {
            let inner = &b[i + 1..i + 37];
            let ok = inner.iter().enumerate().all(|(k, c)| if matches!(k, 8 | 13 | 18 | 23) { *c == b'-' } else { c.is_ascii_hexdigit() });
            if ok {
                out.push_str("<guid>");
                i += 38;
                continue;
            }
        }
        let ch = s[i..].chars().next().unwrap_or(' ');
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_families() {
        assert_eq!(windows_family("c:\\windows\\system32\\svchost.exe"), DirFamily::System32);
        assert_eq!(windows_family("c:\\windows\\system32\\tasks\\x.exe"), DirFamily::WindowsWritable);
        assert_eq!(windows_family("c:\\windows\\temp\\x.exe"), DirFamily::WindowsWritable);
        assert_eq!(windows_family("c:\\windows\\explorer.exe"), DirFamily::WindowsDir);
        assert_eq!(windows_family("c:\\program files (x86)\\a\\b.exe"), DirFamily::ProgramFiles);
        assert_eq!(windows_family("c:\\programdata\\a\\b.exe"), DirFamily::ProgramData);
        assert_eq!(windows_family("c:\\users\\bob\\appdata\\roaming\\x.exe"), DirFamily::UserAppData);
        assert_eq!(windows_family("c:\\users\\bob\\appdata\\local\\temp\\x.exe"), DirFamily::Temp);
        assert_eq!(windows_family("c:\\users\\bob\\appdata\\local\\x\\x.exe"), DirFamily::UserLocalAppData);
        assert_eq!(windows_family("c:\\users\\bob\\downloads\\x.exe"), DirFamily::UserProfile);
        assert_eq!(windows_family("c:\\users\\public\\x.exe"), DirFamily::Public);
        assert_eq!(windows_family("c:\\$recycle.bin\\s-1-5-21-1\\x.exe"), DirFamily::Recycle);
        assert_eq!(windows_family("c:\\x.exe"), DirFamily::DriveRoot);
        assert_eq!(windows_family("d:\\tools\\x.exe"), DirFamily::Other);
        assert_eq!(windows_family("\\\\srv\\share\\x.exe"), DirFamily::Unc);
        assert_eq!(windows_family("x.exe"), DirFamily::Bare);
        assert_eq!(windows_family(""), DirFamily::Bare);
        assert_eq!(expand_windows_path("%SystemRoot%\\System32\\x.dll"), "c:\\windows\\system32\\x.dll");
    }

    #[test]
    fn linux_families() {
        assert_eq!(linux_family("/usr/bin/x"), DirFamily::UsrBin);
        assert_eq!(linux_family("/usr/lib/systemd/x"), DirFamily::UsrLib);
        assert_eq!(linux_family("/tmp/x"), DirFamily::Tmp);
        assert_eq!(linux_family("/dev/shm/x"), DirFamily::DevShm);
        assert_eq!(linux_family("/home/u/.config/x/run"), DirFamily::Hidden);
        assert_eq!(linux_family("/home/u/bin/run"), DirFamily::Home);
        assert_eq!(linux_family("/root/x"), DirFamily::RootHome);
        assert_eq!(linux_family("/opt/x/y"), DirFamily::Opt);
        assert_eq!(linux_family("/etc/cron.daily/x"), DirFamily::Etc);
        assert_eq!(linux_family("/usr/local/bin/x"), DirFamily::UsrLocal);
        assert_eq!(linux_family("run-parts"), DirFamily::Bare);
        assert_eq!(linux_family("./x"), DirFamily::Other);
    }

    /// A path that climbs is in no family: `System32\..\..\ProgramData` is not System32.
    #[test]
    fn a_path_that_climbs_is_in_no_family() {
        assert_eq!(linux_family("/usr/bin/../x"), DirFamily::Other);
        assert_eq!(linux_family("/usr/bin/../../tmp/x"), DirFamily::Other);
        assert_eq!(windows_family("c:\\windows\\system32\\..\\..\\programdata\\x.exe"), DirFamily::Other);
        assert_eq!(windows_family("c:\\windows\\system32/../x.exe"), DirFamily::Other);
    }

    #[test]
    fn name_classes() {
        assert_eq!(classify_name("svchost.exe"), NameClass::Alpha);
        assert_eq!(classify_name("ie4uinit.exe"), NameClass::AlphaDigits);
        assert_eq!(classify_name("a8f3k2q1.exe"), NameClass::DigitHeavy);
        assert_eq!(classify_name("deadbeef01.exe"), NameClass::HexLike);
        assert_eq!(classify_name("x.exe"), NameClass::Tiny);
        assert_eq!(classify_name("ab"), NameClass::Tiny);
        assert_eq!(classify_name("ñandú.exe"), NameClass::Odd);
        assert_eq!(classify_name(""), NameClass::Empty);
        assert_eq!(classify_name("Google Update.exe"), NameClass::Alpha);
        assert_eq!(classify_name("0anacron"), NameClass::AlphaDigits);
        assert_eq!(file_name_of("c:\\a\\b.exe", &['\\', '/']), "b.exe");
        assert_eq!((ext_of("b.exe"), ext_of("noext"), ext_of(".bashrc")), (".exe".to_string(), String::new(), String::new()));
    }

    #[test]
    fn masks() {
        assert_eq!(mask_versions(r"c:\a\16.0\b.dll"), r"c:\a\<ver>\b.dll");
        assert_eq!(mask_versions(r"c:\a\v4.0.30319\b.dll"), r"c:\a\v4.0.30319\b.dll", "a leading letter is a name, not a version");
        assert_eq!(mask_between(r"c:\users\bob\x.exe", r"c:\users\", '\\', "<user>"), r"c:\users\<user>\x.exe");
        assert_eq!(mask_between("/home/alice/.x/run.sh", "/home/", '/', "<user>"), "/home/<user>/.x/run.sh");
        assert!(mask_sids("x s-1-5-21-1004336348-1177238915-682003330-1001 y").contains("<sid>"));
        assert!(mask_guids("x {0123abcd-0123-abcd-0123-0123456789ab} y").contains("<guid>"));
    }
}
