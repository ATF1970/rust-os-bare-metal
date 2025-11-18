pub mod linux;
pub mod windows;

pub enum SyscallResult {
    Success(u64),
    Error(i32),
}

pub trait SyscallHandler {
    fn handle_syscall(&self, num: u64, args: &[u64]) -> SyscallResult;
}

pub struct LinuxSyscallHandler;
pub struct WindowsSyscallHandler;

impl SyscallHandler for LinuxSyscallHandler {
    fn handle_syscall(&self, num: u64, args: &[u64]) -> SyscallResult {
        match num {
            // Linux syscalls
            1 => linux::sys_write(args[0], args[1] as *const u8, args[2]),
            60 => linux::sys_exit(args[0] as i32),
            _ => SyscallResult::Error(-1),
        }
    }
}

impl SyscallHandler for WindowsSyscallHandler {
    fn handle_syscall(&self, num: u64, args: &[u64]) -> SyscallResult {
        match num {
            // Windows API calls
            _ => SyscallResult::Error(-1),
        }
    }
}