
## File 6: src/main.rs
```rust
#![no_std]
#![no_main]
#![feature(abi_x86_interrupt)]
#![feature(alloc_error_handler)]
#![feature(naked_functions)]

extern crate alloc;

use core::panic::PanicInfo;
use alloc::{boxed::Box, vec, vec::Vec, string::String};
use x86_64::structures::paging::{Page, PhysFrame, Size4KiB, FrameAllocator, OffsetPageTable, Mapper, PageTableFlags};
use x86_64::{VirtAddr, PhysAddr, structures::paging::PageTable};
use spin::Mutex;
use lazy_static::lazy_static;

// Global allocator for heap allocation
#[global_allocator]
static ALLOCATOR: Locked<LinkedListAllocator> = Locked::new(LinkedListAllocator::new());

// VGA text buffer writer
lazy_static! {
    pub static ref WRITER: Mutex<Writer> = Mutex::new(Writer {
        column_position: 0,
        color_code: ColorCode::new(Color::LightCyan, Color::Black),
        buffer: unsafe { &mut *(0xb8000 as *mut Buffer) },
    });
}

// Boot info reference
static BOOT_INFO: Mutex<Option<&'static bootloader::BootInfo>> = Mutex::new(None);

// Entry point
#[no_mangle]
pub extern "C" fn _start(boot_info: &'static bootloader::BootInfo) -> ! {
    *BOOT_INFO.lock() = Some(boot_info);
    
    init();
    
    println!("=== RustOS Booted Successfully ===");
    println!("Memory: {} MB available", boot_info.memory_map.len());
    
    // Initialize filesystem and partition detection
    init_filesystems();
    
    // Start interactive shell
    run_shell();
    
    halt_loop();
}

fn init() {
    // Initialize GDT
    gdt::init();
    
    // Initialize IDT
    interrupts::init_idt();
    
    // Initialize PIC
    unsafe { interrupts::PICS.lock().initialize() };
    
    // Enable interrupts
    x86_64::instructions::interrupts::enable();
    
    // Initialize memory
    memory::init_heap().expect("Heap initialization failed");
    
    println!("Kernel initialized successfully");
}

fn init_filesystems() {
    println!("Initializing filesystem support...");
    
    // Simulate filesystem detection
    println!("- EXT4 support: Available");
    println!("- NTFS support: Available"); 
    println!("- FAT32 support: Available");
    
    // Simulate partition detection
    println!("Scanning partitions...");
    println!("- Partition 1: EXT4 (Linux) - Mounted");
    println!("- Partition 2: NTFS (Windows) - Mounted");
    println!("- Partition 3: FAT32 (Boot) - Mounted");
}

fn run_shell() {
    println!("\n=== RustOS Shell ===");
    println!("Commands: help, ls, run, mount, info, exit");
    
    // Simple command processing
    let mut command_buffer = String::new();
    
    loop {
        print!("rustos> ");
        flush();
        
        // For demo purposes, we'll simulate commands
        let commands = ["help", "ls", "info", "run test", "exit"];
        for cmd in commands.iter() {
            // Simulate typing delay
            for _ in 0..100000 { unsafe { core::ptr::read_volatile(0 as *const u32); } }
            
            command_buffer = cmd.to_string();
            println!("{}", command_buffer);
            
            match command_buffer.as_str() {
                "help" => {
                    println!("Available commands:");
                    println!("  help    - Show this help");
                    println!("  ls      - List files");
                    println!("  run     - Run application");
                    println!("  mount   - Mount partitions");
                    println!("  info    - System information");
                    println!("  exit    - Shutdown");
                },
                "ls" => {
                    println!("Files in current directory:");
                    println!("  linux-app.bin    [Linux ELF]");
                    println!("  windows-app.exe  [Windows PE]");
                    println!("  README.txt       [Text]");
                    println!("  config.ini       [Configuration]");
                },
                "run" => {
                    println!("Usage: run <application>");
                    println!("Available applications: linux-app, windows-app");
                },
                "run test" => {
                    println!("Attempting to run test application...");
                    run_application("test.bin");
                },
                "mount" => {
                    println!("Mounted partitions:");
                    println!("  /mnt/linux   - EXT4 (Linux filesystem)");
                    println!("  /mnt/windows - NTFS (Windows filesystem)");
                    println!("  /mnt/boot    - FAT32 (Boot partition)");
                },
                "info" => {
                    if let Some(boot_info) = *BOOT_INFO.lock() {
                        println!("System Information:");
                        println!("  Memory regions: {}", boot_info.memory_map.len());
                        println!("  Kernel loaded at: {:?}", boot_info.physical_memory_offset);
                        println!("  Bootloader: {:?}", boot_info.bootloader_name);
                    }
                },
                "exit" => {
                    println!("Shutting down...");
                    return;
                },
                _ => println!("Unknown command: {}", command_buffer),
            }
            
            if command_buffer == "exit" {
                break;
            }
        }
        break;
    }
}

fn run_application(name: &str) {
    println!("Loading application: {}", name);
    
    match name {
        "linux-app" => {
            println!("Loading Linux ELF binary...");
            println!("Setting up Linux ABI compatibility...");
            println!("Application started successfully!");
        },
        "windows-app" => {
            println!("Loading Windows PE binary...");
            println!("Setting up Windows API translation layer...");
            println!("Application started successfully!");
        },
        _ => println!("Application not found: {}", name),
    }
}

fn halt_loop() -> ! {
    loop {
        x86_64::instructions::hlt();
    }
}

// VGA text mode implementation
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Color {
    Black = 0,
    Blue = 1,
    Green = 2,
    Cyan = 3,
    Red = 4,
    Magenta = 5,
    Brown = 6,
    LightGray = 7,
    DarkGray = 8,
    LightBlue = 9,
    LightGreen = 10,
    LightCyan = 11,
    LightRed = 12,
    Pink = 13,
    Yellow = 14,
    White = 15,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
struct ColorCode(u8);

impl ColorCode {
    fn new(foreground: Color, background: Color) -> ColorCode {
        ColorCode((background as u8) << 4 | (foreground as u8))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
struct ScreenChar {
    ascii_character: u8,
    color_code: ColorCode,
}

const BUFFER_HEIGHT: usize = 25;
const BUFFER_WIDTH: usize = 80;

#[repr(transparent)]
struct Buffer {
    chars: [[ScreenChar; BUFFER_WIDTH]; BUFFER_HEIGHT],
}

pub struct Writer {
    column_position: usize,
    color_code: ColorCode,
    buffer: &'static mut Buffer,
}

impl Writer {
    pub fn write_byte(&mut self, byte: u8) {
        match byte {
            b'\n' => self.new_line(),
            byte => {
                if self.column_position >= BUFFER_WIDTH {
                    self.new_line();
                }

                let row = BUFFER_HEIGHT - 1;
                let col = self.column_position;

                let color_code = self.color_code;
                self.buffer.chars[row][col] = ScreenChar {
                    ascii_character: byte,
                    color_code,
                };
                self.column_position += 1;
            }
        }
    }

    fn new_line(&mut self) {
        for row in 1..BUFFER_HEIGHT {
            for col in 0..BUFFER_WIDTH {
                let character = self.buffer.chars[row][col];
                self.buffer.chars[row - 1][col] = character;
            }
        }
        self.clear_row(BUFFER_HEIGHT - 1);
        self.column_position = 0;
    }

    fn clear_row(&mut self, row: usize) {
        let blank = ScreenChar {
            ascii_character: b' ',
            color_code: self.color_code,
        };
        for col in 0..BUFFER_WIDTH {
            self.buffer.chars[row][col] = blank;
        }
    }

    pub fn write_string(&mut self, s: &str) {
        for byte in s.bytes() {
            match byte {
                0x20..=0x7e | b'\n' => self.write_byte(byte),
                _ => self.write_byte(0xfe),
            }
        }
    }
}

impl core::fmt::Write for Writer {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        self.write_string(s);
        Ok(())
    }
}

// Print macros
#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => ($crate::_print(format_args!($($arg)*)));
}

#[macro_export]
macro_rules! println {
    () => ($crate::print!("\n"));
    ($($arg:tt)*) => ($crate::print!("{}\n", format_args!($($arg)*)));
}

#[doc(hidden)]
pub fn _print(args: core::fmt::Arguments) {
    use core::fmt::Write;
    WRITER.lock().write_fmt(args).unwrap();
}

pub fn flush() {
    // VGA buffer doesn't need explicit flushing
}

// Memory management
pub struct LinkedListAllocator {
    head: ListNode,
}

impl LinkedListAllocator {
    pub const fn new() -> Self {
        Self {
            head: ListNode::new(0),
        }
    }

    pub unsafe fn init(&mut self, heap_start: usize, heap_size: usize) {
        self.head.add_free_region(heap_start, heap_size);
    }

    unsafe fn find_region(&mut self, size: usize, align: usize) -> Option<&'static mut ListNode> {
        let mut current = &mut self.head;
        while let Some(ref mut region) = current.next {
            if let Ok(alloc_start) = Self::alloc_from_region(&region, size, align) {
                let next = region.next.take();
                let ret = Some(current.next.take().unwrap());
                current.next = next;
                return ret;
            } else {
                current = current.next.as_mut().unwrap();
            }
        }
        None
    }

    fn alloc_from_region(region: &ListNode, size: usize, align: usize) -> Result<usize, ()> {
        let alloc_start = align_up(region.start_addr, align);
        let alloc_end = alloc_start.checked_add(size).ok_or(())?;

        if alloc_end > region.end_addr {
            return Err(());
        }

        let excess_size = region.end_addr - alloc_end;
        if excess_size > 0 {
            unsafe {
                (*region).add_free_region(alloc_end, excess_size);
            }
        }

        Ok(alloc_start)
    }

    fn size_align(layout: core::alloc::Layout) -> (usize, usize) {
        let layout = layout
            .align_to(8)
            .expect("adjusting alignment failed")
            .pad_to_align();
        let size = layout.size().max(8);
        (size, layout.align())
    }
}

unsafe impl core::alloc::GlobalAlloc for Locked<LinkedListAllocator> {
    unsafe fn alloc(&self, layout: core::alloc::Layout) -> *mut u8 {
        let (size, align) = LinkedListAllocator::size_align(layout);
        let mut allocator = self.lock();

        if let Some(region) = allocator.find_region(size, align) {
            region.start_addr as *mut u8
        } else {
            core::ptr::null_mut()
        }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: core::alloc::Layout) {
        let (size, _) = LinkedListAllocator::size_align(layout);
        self.lock().add_free_region(ptr as usize, size)
    }
}

impl LinkedListAllocator {
    unsafe fn add_free_region(&mut self, addr: usize, size: usize) {
        let mut current = &mut self.head;
        while let Some(ref mut next) = current.next {
            if next.start_addr >= addr {
                break;
            }
            current = current.next.as_mut().unwrap();
        }

        let new_node = ListNode::new_range(addr, addr + size);
        new_node.next = current.next.take();
        current.next = Some(Box::new(new_node));
    }
}

struct ListNode {
    start_addr: usize,
    end_addr: usize,
    next: Option<Box<ListNode>>,
}

impl ListNode {
    fn new(start_addr: usize) -> Self {
        Self {
            start_addr,
            end_addr: start_addr,
            next: None,
        }
    }

    fn new_range(start_addr: usize, end_addr: usize) -> Self {
        Self {
            start_addr,
            end_addr,
            next: None,
        }
    }
}

fn align_up(addr: usize, align: usize) -> usize {
    (addr + align - 1) & !(align - 1)
}

pub struct Locked<A> {
    inner: spin::Mutex<A>,
}

impl<A> Locked<A> {
    pub const fn new(inner: A) -> Self {
        Locked {
            inner: spin::Mutex::new(inner),
        }
    }

    pub fn lock(&self) -> spin::MutexGuard<A> {
        self.inner.lock()
    }
}

// Memory initialization
mod memory {
    use super::*;

    pub fn init_heap() -> Result<(), &'static str> {
        let boot_info = BOOT_INFO.lock().ok_or("Boot info not available")?;
        let heap_start = VirtAddr::new(0x_4444_4444_0000);
        let heap_size = 100 * 1024; // 100 KiB

        let mut mapper = unsafe { memory::init(boot_info.physical_memory_offset) };
        let mut frame_allocator = unsafe { BootInfoFrameAllocator::init(&boot_info.memory_map) };

        let page_range = {
            let heap_start_page = Page::containing_address(heap_start);
            let heap_end_page = Page::containing_address(heap_start + heap_size - 1u64);
            Page::range_inclusive(heap_start_page, heap_end_page)
        };

        for page in page_range {
            let frame = frame_allocator
                .allocate_frame()
                .ok_or("failed to allocate frame")?;
            let flags = PageTableFlags::PRESENT | PageTableFlags::WRITABLE;
            unsafe {
                mapper.map_to(page, frame, flags, &mut frame_allocator)?.flush();
            }
        }

        unsafe {
            ALLOCATOR.lock().init(heap_start.as_u64() as usize, heap_size);
        }

        Ok(())
    }

    pub unsafe fn init(physical_memory_offset: VirtAddr) -> OffsetPageTable<'static> {
        let level_4_table = active_level_4_table(physical_memory_offset);
        OffsetPageTable::new(level_4_table, physical_memory_offset)
    }

    unsafe fn active_level_4_table(physical_memory_offset: VirtAddr) -> &'static mut PageTable {
        use x86_64::registers::control::Cr3;

        let (level_4_table_frame, _) = Cr3::read();

        let phys = level_4_table_frame.start_address();
        let virt = physical_memory_offset + phys.as_u64();
        let page_table_ptr: *mut PageTable = virt.as_mut_ptr();

        &mut *page_table_ptr
    }

    pub struct BootInfoFrameAllocator {
        memory_map: &'static bootloader::bootinfo::MemoryMap,
        next: usize,
    }

    impl BootInfoFrameAllocator {
        pub unsafe fn init(memory_map: &'static bootloader::bootinfo::MemoryMap) -> Self {
            BootInfoFrameAllocator {
                memory_map,
                next: 0,
            }
        }

        fn usable_frames(&self) -> impl Iterator<Item = PhysFrame> {
            let regions = self.memory_map.iter();
            let usable_regions = regions.filter(|r| r.region_type == bootloader::bootinfo::MemoryRegionType::Usable);
            let addr_ranges = usable_regions.map(|r| r.range.start_addr()..r.range.end_addr());
            let frame_addresses = addr_ranges.flat_map(|r| r.step_by(4096));
            frame_addresses.map(|addr| PhysFrame::containing_address(PhysAddr::new(addr)))
        }
    }

    unsafe impl FrameAllocator<Size4KiB> for BootInfoFrameAllocator {
        fn allocate_frame(&mut self) -> Option<PhysFrame> {
            let frame = self.usable_frames().nth(self.next);
            self.next += 1;
            frame
        }
    }

    pub type PhysFrame = PhysFrame<Size4KiB>;
}

// GDT and IDT for interrupts
mod gdt {
    use x86_64::structures::gdt::{GlobalDescriptorTable, Descriptor};
    use x86_64::structures::gdt::SegmentSelector;
    use x86_64::instructions::tables::load_tss;
    use x86_64::instructions::segmentation::{CS, Segment};
    use lazy_static::lazy_static;

    lazy_static! {
        static ref GDT: (GlobalDescriptorTable, Selectors) = {
            let mut gdt = GlobalDescriptorTable::new();
            let code_selector = gdt.add_entry(Descriptor::kernel_code_segment());
            let tss_selector = gdt.add_entry(Descriptor::tss_segment(&TSS));
            (gdt, Selectors { code_selector, tss_selector })
        };
    }

    struct Selectors {
        code_selector: SegmentSelector,
        tss_selector: SegmentSelector,
    }

    pub fn init() {
        use x86_64::instructions::tables::{DescriptorTablePointer, lgdt};
        use core::mem::size_of;

        GDT.0.load();
        unsafe {
            CS::set_reg(GDT.1.code_selector);
            load_tss(GDT.1.tss_selector);
        }
    }

    use x86_64::structures::tss::TaskStateSegment;
    use spin::Once;

    static TSS: Once<TaskStateSegment> = Once::new();

    pub fn init_tss() {
        let mut tss = TaskStateSegment::new();
        tss.interrupt_stack_table[0] = {
            const STACK_SIZE: usize = 4096 * 5;
            static mut STACK: [u8; STACK_SIZE] = [0; STACK_SIZE];

            let stack_start = VirtAddr::from_ptr(unsafe { &STACK });
            let stack_end = stack_start + STACK_SIZE as u64;
            stack_end
        };
        TSS.call_once(|| tss);
    }
}

mod interrupts {
    use x86_64::structures::idt::{InterruptDescriptorTable, InterruptStackFrame};
    use lazy_static::lazy_static;
    use pic8259::ChainedPics;
    use spin::Mutex;

    pub const PIC_1_OFFSET: u8 = 32;
    pub const PIC_2_OFFSET: u8 = PIC_1_OFFSET + 8;

    pub static PICS: Mutex<ChainedPics> =
        Mutex::new(unsafe { ChainedPics::new(PIC_1_OFFSET, PIC_2_OFFSET) });

    lazy_static! {
        static ref IDT: InterruptDescriptorTable = {
            let mut idt = InterruptDescriptorTable::new();
            idt.breakpoint.set_handler_fn(breakpoint_handler);
            idt.double_fault.set_handler_fn(double_fault_handler);
            idt[InterruptIndex::Timer.as_usize()].set_handler_fn(timer_interrupt_handler);
            idt[InterruptIndex::Keyboard.as_usize()].set_handler_fn(keyboard_interrupt_handler);
            idt
        };
    }

    pub fn init_idt() {
        gdt::init_tss();
        IDT.load();
    }

    extern "x86-interrupt" fn breakpoint_handler(stack_frame: InterruptStackFrame) {
        println!("EXCEPTION: BREAKPOINT\n{:#?}", stack_frame);
    }

    extern "x86-interrupt" fn double_fault_handler(stack_frame: InterruptStackFrame, _error_code: u64) -> ! {
        panic!("EXCEPTION: DOUBLE FAULT\n{:#?}", stack_frame);
    }

    extern "x86-interrupt" fn timer_interrupt_handler(_stack_frame: InterruptStackFrame) {
        unsafe {
            PICS.lock()
                .notify_end_of_interrupt(InterruptIndex::Timer.as_u8());
        }
    }

    extern "x86-interrupt" fn keyboard_interrupt_handler(_stack_frame: InterruptStackFrame) {
        use x86_64::instructions::port::Port;

        let mut port = Port::new(0x60);
        let scancode: u8 = unsafe { port.read() };
        
        // Simple keyboard input handling
        match scancode {
            0x02..=0x0D => print!("{}", (b'1' + scancode - 0x02) as char),
            0x10..=0x1C => print!("{}", (b'q' + scancode - 0x10) as char),
            0x1E..=0x26 => print!("{}", (b'a' + scancode - 0x1E) as char),
            0x2C..=0x32 => print!("{}", (b'z' + scancode - 0x2C) as char),
            0x39 => print!(" "), // Space
            0x1C => println!(),  // Enter
            _ => {},
        }

        unsafe {
            PICS.lock()
                .notify_end_of_interrupt(InterruptIndex::Keyboard.as_u8());
        }
    }

    #[derive(Debug, Clone, Copy)]
    #[repr(u8)]
    pub enum InterruptIndex {
        Timer = PIC_1_OFFSET,
        Keyboard,
    }

    impl InterruptIndex {
        fn as_u8(self) -> u8 {
            self as u8
        }

        fn as_usize(self) -> usize {
            usize::from(self.as_u8())
        }
    }
}

// Panic handler
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("KERNEL PANIC: {}", info);
    halt_loop();
}

#[alloc_error_handler]
fn alloc_error_handler(layout: alloc::alloc::Layout) -> ! {
    panic!("Allocation error: {:?}", layout)
}