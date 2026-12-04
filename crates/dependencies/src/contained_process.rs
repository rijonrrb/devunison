//! Windows diagnostic process creation with creation-time job containment and an explicit inherited handle list.
//! This is a resource/process boundary, not an OS security sandbox.
#![cfg(windows)]
use std::{
    ffi::{OsStr, OsString},
    fs::File,
    os::windows::{ffi::OsStrExt, io::AsRawHandle},
    path::Path,
    process::Command,
    time::{Duration, Instant},
};
use std::{
    mem::{size_of, size_of_val, zeroed},
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::{
        CloseHandle, DuplicateHandle, DUPLICATE_SAME_ACCESS, HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT,
    },
    System::{JobObjects::*, Threading::*},
};
struct Handle(HANDLE);
impl Drop for Handle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                CloseHandle(self.0);
            }
        }
    }
}
struct Attributes {
    _storage: Vec<usize>,
    ptr: LPPROC_THREAD_ATTRIBUTE_LIST,
}
impl Drop for Attributes {
    fn drop(&mut self) {
        unsafe { DeleteProcThreadAttributeList(self.ptr) }
    }
}
fn wide(s: &OsStr) -> Result<Vec<u16>, &'static str> {
    let mut v: Vec<_> = s.encode_wide().collect();
    if v.contains(&0) {
        return Err("invalid_command");
    }
    v.push(0);
    Ok(v)
}
fn quote(s: &OsStr, out: &mut Vec<u16>) -> Result<(), &'static str> {
    let v: Vec<_> = s.encode_wide().collect();
    if v.contains(&0) {
        return Err("invalid_command");
    }
    const B: u16 = b'\\' as u16;
    const Q: u16 = b'"' as u16;
    out.push(Q);
    let mut slashes = 0;
    for c in v {
        if c == B {
            slashes += 1;
            continue;
        }
        if c == Q {
            out.extend(std::iter::repeat_n(B, slashes * 2 + 1))
        } else {
            out.extend(std::iter::repeat_n(B, slashes))
        }
        slashes = 0;
        out.push(c)
    }
    out.extend(std::iter::repeat_n(B, slashes * 2));
    out.push(Q);
    Ok(())
}
fn duplicate(file: &File) -> Result<Handle, &'static str> {
    let mut h = null_mut();
    let p = unsafe { GetCurrentProcess() };
    if unsafe {
        DuplicateHandle(
            p,
            file.as_raw_handle(),
            p,
            &mut h,
            0,
            1,
            DUPLICATE_SAME_ACCESS,
        )
    } == 0
    {
        return Err("handle_unavailable");
    }
    Ok(Handle(h))
}
fn create_job() -> Result<Handle, &'static str> {
    let h = Handle(unsafe { CreateJobObjectW(null(), null()) });
    if h.0.is_null() {
        return Err("job_unavailable");
    }
    let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { zeroed() };
    info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
        | JOB_OBJECT_LIMIT_ACTIVE_PROCESS
        | JOB_OBJECT_LIMIT_PROCESS_MEMORY
        | JOB_OBJECT_LIMIT_JOB_MEMORY;
    info.BasicLimitInformation.ActiveProcessLimit = 1;
    info.ProcessMemoryLimit = 1024 * 1024 * 1024;
    info.JobMemoryLimit = 1024 * 1024 * 1024;
    if unsafe {
        SetInformationJobObject(
            h.0,
            JobObjectExtendedLimitInformation,
            (&info as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
            size_of_val(&info) as u32,
        )
    } == 0
    {
        return Err("job_unavailable");
    }
    Ok(h)
}
fn attributes(handles: &[HANDLE; 3], jobs: &[HANDLE; 1]) -> Result<Attributes, &'static str> {
    let mut len = 0usize;
    unsafe {
        InitializeProcThreadAttributeList(null_mut(), 2, 0, &mut len);
    }
    if len == 0 || len > 65536 {
        return Err("job_unavailable");
    }
    let mut storage = vec![0usize; len.div_ceil(size_of::<usize>())];
    let ptr = storage.as_mut_ptr().cast();
    if unsafe { InitializeProcThreadAttributeList(ptr, 2, 0, &mut len) } == 0 {
        return Err("job_unavailable");
    }
    let attrs = Attributes {
        _storage: storage,
        ptr,
    };
    for (id, data, len) in [
        (
            PROC_THREAD_ATTRIBUTE_HANDLE_LIST,
            handles.as_ptr().cast(),
            size_of_val(handles),
        ),
        (
            PROC_THREAD_ATTRIBUTE_JOB_LIST,
            jobs.as_ptr().cast(),
            size_of_val(jobs),
        ),
    ] {
        if unsafe {
            UpdateProcThreadAttribute(attrs.ptr, 0, id as usize, data, len, null_mut(), null())
        } == 0
        {
            return Err("job_unavailable");
        }
    }
    Ok(attrs)
}
fn env_block(cmd: &Command) -> Result<Vec<u16>, &'static str> {
    // All callers use isolated_command; only explicit environment entries are inherited.
    let mut env: Vec<(OsString, OsString)> = cmd
        .get_envs()
        .filter_map(|(k, v)| v.map(|v| (k.to_owned(), v.to_owned())))
        .collect();
    env.sort_by_key(|(k, _)| k.to_string_lossy().to_ascii_uppercase());
    let mut out = vec![];
    for (k, v) in env {
        let k: Vec<_> = k.encode_wide().collect();
        let v: Vec<_> = v.encode_wide().collect();
        if k.is_empty() || k.contains(&0) || k.contains(&(b'=' as u16)) || v.contains(&0) {
            return Err("invalid_environment");
        }
        out.extend(k);
        out.push(b'=' as u16);
        out.extend(v);
        out.push(0)
    }
    if out.is_empty() {
        out.push(0)
    }
    out.push(0);
    Ok(out)
}
pub(crate) fn run(
    cmd: &Command,
    work: &Path,
    stdout: &File,
    stderr: &File,
    timeout: Duration,
) -> Result<(), &'static str> {
    let exe = Path::new(cmd.get_program());
    if !crate::probe::safe_dir(exe) || !exe.is_file() || cmd.get_current_dir() != Some(work) {
        return Err("invalid_command");
    }
    // Some Windows runtimes discover their configuration relative to GetModuleFileName.
    // Use a conventional DOS path only when it canonicalizes to the same already-checked file.
    let exe_display = exe.to_string_lossy();
    let normal = exe_display
        .strip_prefix(r"\\?\")
        .map(std::path::PathBuf::from)
        .filter(|p| {
            p.as_os_str().encode_wide().count() < 260
                && std::fs::canonicalize(p)
                    .is_ok_and(|c| c.to_string_lossy().eq_ignore_ascii_case(&exe_display))
        });
    let launch = normal.as_deref().unwrap_or(exe);
    let app = wide(launch.as_os_str())?;
    let cwd = wide(work.as_os_str())?;
    let mut command = vec![];
    quote(launch.as_os_str(), &mut command)?;
    for arg in cmd.get_args() {
        command.push(b' ' as u16);
        quote(arg, &mut command)?
    }
    command.push(0);
    if command.len() > 32767 {
        return Err("invalid_command");
    }
    let env = env_block(cmd)?;
    let nullin = File::open("NUL").map_err(|_| "handle_unavailable")?;
    let input = duplicate(&nullin)?;
    let output = duplicate(stdout)?;
    let error = duplicate(stderr)?;
    let job = create_job()?;
    let handles = [input.0, output.0, error.0];
    let jobs = [job.0];
    let attrs = attributes(&handles, &jobs)?;
    let mut si: STARTUPINFOEXW = unsafe { zeroed() };
    si.StartupInfo.cb = size_of::<STARTUPINFOEXW>() as u32;
    si.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
    si.StartupInfo.hStdInput = input.0;
    si.StartupInfo.hStdOutput = output.0;
    si.StartupInfo.hStdError = error.0;
    si.lpAttributeList = attrs.ptr;
    let mut pi: PROCESS_INFORMATION = unsafe { zeroed() };
    let ok = unsafe {
        CreateProcessW(
            app.as_ptr(),
            command.as_mut_ptr(),
            null(),
            null(),
            1,
            CREATE_NO_WINDOW | CREATE_UNICODE_ENVIRONMENT | EXTENDED_STARTUPINFO_PRESENT,
            env.as_ptr().cast(),
            cwd.as_ptr(),
            &si.StartupInfo,
            &mut pi,
        )
    };
    if ok == 0 {
        return Err("contained_spawn_failed");
    }
    let process = Handle(pi.hProcess);
    let thread = Handle(pi.hThread);
    drop(thread);
    // The job and the handle allowlist are attached at process creation, before user-mode code runs.
    drop(attrs);
    drop(input);
    drop(output);
    drop(error);
    let start = Instant::now();
    let mut last_quota = Instant::now();
    loop {
        let exceeded = stdout.metadata().map_or(true, |m| m.len() > 65536)
            || stderr.metadata().map_or(true, |m| m.len() > 65536);
        if start.elapsed() > timeout || exceeded {
            unsafe {
                TerminateJobObject(job.0, 1);
                WaitForSingleObject(process.0, 5000);
            }
            return Err("timeout_or_output_limit");
        }
        if last_quota.elapsed() >= Duration::from_millis(250) {
            if !crate::probe::scratch_within(work, 64 * 1024 * 1024, 2000) {
                unsafe {
                    TerminateJobObject(job.0, 1);
                    WaitForSingleObject(process.0, 5000);
                }
                return Err("scratch_limit");
            }
            last_quota = Instant::now();
        }
        match unsafe { WaitForSingleObject(process.0, 25) } {
            WAIT_TIMEOUT => continue,
            WAIT_OBJECT_0 => {
                let mut status = 0;
                if unsafe { GetExitCodeProcess(process.0, &mut status) } == 0 {
                    return Err("wait_failed");
                }
                if status != 0 {
                    return Err("nonzero_exit");
                }
                break;
            }
            _ => return Err("wait_failed"),
        }
    }
    drop(job);
    if !crate::probe::scratch_within(work, 64 * 1024 * 1024, 2000) {
        return Err("scratch_limit");
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::os::windows::ffi::OsStringExt;
    #[test]
    fn command_quoting_handles_unicode_and_terminal_backslashes() {
        let mut v = vec![];
        quote(OsStr::new(r#"a b\c\"d\"#), &mut v).unwrap();
        let s = OsString::from_wide(&v).to_string_lossy().into_owned();
        assert_eq!(s, r#""a b\c\\\"d\\""#);
    }
    #[test]
    fn environment_is_explicit_and_double_nul_terminated() {
        let mut c = Command::new("example.exe");
        c.env_clear().env("Z", "2").env("A", "1");
        let v = env_block(&c).unwrap();
        assert_eq!(String::from_utf16(&v).unwrap(), "A=1\0Z=2\0\0");
    }

    #[test]
    fn contained_child_fixture() {
        if std::env::var_os("DEVUNISON_CONTAINMENT_FIXTURE").is_none() {
            return;
        }
        let mut in_job = 0;
        assert_ne!(
            unsafe { IsProcessInJob(GetCurrentProcess(), null_mut(), &mut in_job) },
            0
        );
        assert_ne!(in_job, 0);
        let result=Command::new(std::env::current_exe().unwrap()).args(["--exact","contained_process::tests::command_quoting_handles_unicode_and_terminal_backslashes"]).status();
        assert!(
            !result.is_ok_and(|s| s.success()),
            "a second process ran despite active-process limit"
        );
        assert!(std::env::var_os("DEVUNISON_PARENT_SECRET_FIXTURE").is_none());
        println!("contained_child_blocked");
    }
    #[test]
    fn creation_time_job_denies_additional_process() {
        let root = std::env::temp_dir().join(format!(
            "du-job-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&root).unwrap();
        let exe = std::env::current_exe().unwrap();
        let mut cmd = crate::probe::isolated_command(&exe, &root).unwrap();
        cmd.args([
            "--exact",
            "contained_process::tests::contained_child_fixture",
            "--nocapture",
        ])
        .env("DEVUNISON_CONTAINMENT_FIXTURE", "1");
        let result = crate::probe::run_bounded(cmd, &root, Duration::from_secs(10));
        for name in ["stdout.txt", "stderr.txt"] {
            let _ = std::fs::remove_file(root.join(name));
        }
        let _ = std::fs::remove_dir(&root);
        let (out, _) = result.expect("contained fixture must run");
        assert!(out.contains("contained_child_blocked"));
    }
}
