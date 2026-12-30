#![no_std]

use core::alloc::Layout;
use core::arch::{asm, naked_asm};
use core::ptr::{self, addr_of_mut};
use core::sync::atomic::{Ordering, compiler_fence};
use core::time::Duration;

use esp32c5::{CLIC, INTERRUPT_CORE0, INTPRI, Interrupt};
use eva_kernel::{allocator, kprintln, port, rt};

mod app_desc;

#[unsafe(naked)]
#[unsafe(no_mangle)]
unsafe extern "C" fn Entry() {
    naked_asm!(
        // interrupts off
        "
        csrci mstatus, 8
        ",
        // Temporary interrupt vector table for CPU faults
        "
        la t0, 5f
        csrw mtvec, t0
        ",
        // Set the gp register
        "
        .option push
        .option norelax             // with relax on global addresses 
                                    // could be computed relative to $gp
        la gp, __global_pointer$
        .option pop
        //la sp, __stack_start
        ",
        // Zeroing .sbss
        "
        la t0, __sbss
        la t1, __ebss
    3:  bgeu t0, t1, 4f
        sw zero, 0(t0)
        addi t0, t0, 4
        j 3b
    4:  jal {init_stage1}
        ",
        // Restore new context
        "
        tail {ctx_restore}
        ",
        // Interrupt handler for early excpetion
        // mtvec needs 64-byte alignment
        "
        .balign 64
    5:  j 5b
        ",
        init_stage1 = sym init_stage1,
        ctx_restore = sym CtxRestore
    )
}

#[unsafe(naked)]
#[unsafe(no_mangle)]
#[unsafe(link_section = ".text.ctx_switch")] // aligned by the linker script
unsafe extern "C" fn CtxSwitch() {
    naked_asm!(
        // Save current context
        "
        // Use scratch register to save t6
        csrw mscratch, t6
        lw t6, {switchctx}

        sw ra, 0(t6)
        sw sp, 4(t6)
        sw gp, 8(t6)
        sw tp, 12(t6)
        sw t0, 16(t6)
        sw t1, 20(t6)
        sw t2, 24(t6)
        sw s0, 28(t6)
        sw s1, 32(t6)
        sw a0, 36(t6)
        sw a1, 40(t6)
        sw a2, 44(t6)
        sw a3, 48(t6)
        sw a4, 52(t6)
        sw a5, 56(t6)
        sw a6, 60(t6)
        sw a7, 64(t6)
        sw s2, 68(t6)
        sw s3, 72(t6)
        sw s4, 76(t6)
        sw s5, 80(t6)
        sw s6, 84(t6)
        sw s7, 88(t6)
        sw s8, 92(t6)
        sw s9, 96(t6)
        sw s10, 100(t6)
        sw s11, 104(t6)
        sw t3, 108(t6)
        sw t4, 112(t6)
        sw t5, 116(t6)

        // Now we can use t0 to correctly save t6
        csrr t0, mscratch
        sw t0, 120(t6)

        // Save status registers
        csrr t0, mepc
        sw t0, 124(t6)
        csrr t0, mstatus
        sw t0, 128(t6)
        ",
        // Call into scheduler
        "
        jal {scheduler_tick}
        ",
        // Restore new context
        "
        tail {ctx_restore}
        ",
        switchctx = sym SWITCHCTX,
        scheduler_tick = sym scheduler_tick,
        ctx_restore = sym CtxRestore
    );
}

#[unsafe(naked)]
#[unsafe(no_mangle)]
unsafe extern "C" fn CtxRestore() {
    naked_asm!(
        // Restore new context
        "
        lw t6, {switchctx}

        // Restore status registers
        lw t0, 124(t6)
        csrw  mepc, t0
        lw t0, 128(t6)
        csrw mstatus, t0

        lw ra, 0(t6)
        lw sp, 4(t6)
        lw gp, 8(t6)
        lw tp, 12(t6)
        lw t0, 16(t6)
        lw t1, 20(t6)
        lw t2, 24(t6)
        lw s0, 28(t6)
        lw s1, 32(t6)
        lw a0, 36(t6)
        lw a1, 40(t6)
        lw a2, 44(t6)
        lw a3, 48(t6)
        lw a4, 52(t6)
        lw a5, 56(t6)
        lw a6, 60(t6)
        lw a7, 64(t6)
        lw s2, 68(t6)
        lw s3, 72(t6)
        lw s4, 76(t6)
        lw s5, 80(t6)
        lw s6, 84(t6)
        lw s7, 88(t6)
        lw s8, 92(t6)
        lw s9, 96(t6)
        lw s10, 100(t6)
        lw s11, 104(t6)
        lw t3, 108(t6)
        lw t4, 112(t6)
        lw t5, 116(t6)
        lw t6, 120(t6)
        ",
        "
        mret
        ",
        switchctx = sym SWITCHCTX
    );
}

#[repr(C)]
#[derive(Debug)]
struct SwitchCtx {
    pub ra: u32,        // 0   (x1)
    pub sp: u32,        // 4   (x2)
    pub gp: u32,        // 8   (x3)
    pub tp: u32,        // 12  (x4)
    pub t0: u32,        // 16  (x5)
    pub t1: u32,        // 20  (x6)
    pub t2: u32,        // 24  (x7)
    pub s0: u32,        // 28  (x8)
    pub s1: u32,        // 32  (x9)
    pub a0: u32,        // 36  (x10)
    pub a1: u32,        // 40  (x11)
    pub a2: u32,        // 44  (x12)
    pub a3: u32,        // 48  (x13)
    pub a4: u32,        // 52  (x14)
    pub a5: u32,        // 56  (x15)
    pub a6: u32,        // 60  (x16)
    pub a7: u32,        // 64  (x17)
    pub s2: u32,        // 68  (x18)
    pub s3: u32,        // 72  (x19)
    pub s4: u32,        // 76  (x20)
    pub s5: u32,        // 80  (x21)
    pub s6: u32,        // 84  (x22)
    pub s7: u32,        // 88  (x23)
    pub s8: u32,        // 92  (x24)
    pub s9: u32,        // 96  (x25)
    pub s10: u32,       // 100 (x26)
    pub s11: u32,       // 104 (x27)
    pub t3: u32,        // 108 (x28)
    pub t4: u32,        // 112 (x29)
    pub t5: u32,        // 116 (x30)
    pub t6: u32,        // 120 (x31)
    pub mepc: u32,      // 124
    pub mstatus: u32,   // 128
    pub _pad: [u32; 3], // 132..144 (16-byte alignment)
}

static mut NULL_SWITCHCTX: SwitchCtx = SwitchCtx {
    ra: 0,
    sp: 0,
    gp: 0,
    tp: 0,
    t0: 0,
    t1: 0,
    t2: 0,
    s0: 0,
    s1: 0,
    a0: 0,
    a1: 0,
    a2: 0,
    a3: 0,
    a4: 0,
    a5: 0,
    a6: 0,
    a7: 0,
    s2: 0,
    s3: 0,
    s4: 0,
    s5: 0,
    s6: 0,
    s7: 0,
    s8: 0,
    s9: 0,
    s10: 0,
    s11: 0,
    t3: 0,
    t4: 0,
    t5: 0,
    t6: 0,
    mepc: 0,
    mstatus: 0,
    _pad: [0; 3],
};

const MSTATUS_MPIE: u32 = 1 << 7;
const MSTATUS_MPP_M: u32 = 0b11 << 11;
const INITIAL_MSTATUS: u32 = MSTATUS_MPIE | MSTATUS_MPP_M;

const CTX_SWITCH_LINE: usize = 0x10;

const TICKS_PER_MS: u64 = 16_000; // SYSTIMER runs at 16 MHz
const TICK_MS: u64 = 10;

// Disable WDTs
const KEY: u32 = 0x50D8_3AA1;

static mut SWITCHCTX: *mut SwitchCtx = addr_of_mut!(NULL_SWITCHCTX);
static mut SW0_REG: *mut u32 = core::ptr::null_mut();

unsafe extern "C" fn init_stage1() {
    let wdt = unsafe { &*esp32c5::LP_WDT::ptr() };
    unsafe {
        // RTC watchdog
        wdt.wdtwprotect().write(|w| w.bits(KEY));
        wdt.wdtconfig0()
            .modify(|_, w| w.wdt_en().clear_bit().wdt_flashboot_mod_en().clear_bit());
        wdt.wdtwprotect().write(|w| w.bits(0));
        // Super watchdog
        wdt.swd_wprotect().write(|w| w.bits(KEY));
        wdt.swd_conf().modify(|_, w| w.swd_auto_feed_en().set_bit());
        wdt.swd_wprotect().write(|w| w.bits(0));
    }

    rtt_target::rtt_init! {
        up: {
            0: {
                size: 1024,
                mode: rtt_target::ChannelMode::BlockIfFull,
                name: "Terminal"
            }
        }
        down: {
            0: {
                size: 128,
                name: "Terminal"
            }
        }
    };

    kprintln!("--- EVA BOOTLOG ---");
    kprintln!("-> EVA logger    [online]");

    let sp: u32;
    unsafe {
        asm!("mv {}, sp", out(reg) sp);
    }
    kprintln!("SP: {:#x}", sp);

    // Initialize allocator
    {
        unsafe extern "C" {
            unsafe static mut __heap_start: ();
            unsafe static mut __heap_end: ();
        }

        unsafe {
            allocator::init(addr_of_mut!(__heap_start), addr_of_mut!(__heap_end));
        }

        kprintln!("-> EVA allocator [online]");
    }

    init_context_switcher();
    init_systimer();
    init_tick_timer();

    // Spawn first thread
    rt::spawn(64 * 1024, 0, init_stage2, c"Main", ptr::null_mut());

    unsafe {
        // Launch the scheduler
        rt::init();
    }
    
}

extern "C" fn init_stage2(_: *mut ()) {
    // Yay this is the first thread!
    kprintln!("-> EVA scheduler [online]");
    kprintln!("Pivoting control to user code, good luck!");
    kprintln!("--- EVA BOOTLOG ---");

    eva_kernel::kmain::invoke();
}

fn init_tick_timer() {
    let timer = unsafe { &*esp32c5::SYSTIMER::ptr() };
    let matrix = unsafe { &*INTERRUPT_CORE0::ptr() };

    // Route the alarm to the context switch line
    matrix
        .core_0_intr_map(Interrupt::SYSTIMER_TARGET0 as usize)
        .modify(|_, w| unsafe { w.map().bits(CTX_SWITCH_LINE as u8) });

    // Alarm 0: counter unit 0, one period every 10 ms
    timer.target_conf(0).write(|w| unsafe {
        w.timer_unit_sel()
            .clear_bit()
            .period()
            .bits((TICK_MS * TICKS_PER_MS) as u32)
    });
    timer.comp_load(0).write(|w| w.load().set_bit());
    timer
        .target_conf(0)
        .modify(|_, w| w.period_mode().set_bit());
    timer.conf().modify(|_, w| w.target0_work_en().set_bit());
    timer.int_ena().modify(|_, w| w.target0().set_bit());
}

fn init_systimer() {
    let timer = unsafe { &*esp32c5::SYSTIMER::ptr() };
    timer
        .conf()
        .modify(|_, w| w.clk_en().set_bit().timer_unit0_work_en().set_bit());
}

fn ticks() -> u64 {
    let timer = unsafe { &*esp32c5::SYSTIMER::ptr() };

    // Latch the counter and wait until it can be read
    timer.unit_op(0).write(|w| w.update().set_bit());
    while !timer.unit_op(0).read().value_valid().bit_is_set() {}

    // Two 32-bit halves: retry if the value changed between the reads
    let value = timer.unit_value(0);
    loop {
        let lo = value.lo().read().bits();
        let hi = value.hi().read().bits();
        if lo == value.lo().read().bits() {
            return ((hi as u64) << 32) | lo as u64;
        }
    }
}

struct Cs;

unsafe impl critical_section::Impl for Cs {
    unsafe fn acquire() -> bool {
        let mstatus: u32;
        unsafe {
            asm!("csrr {}, mstatus",out(reg) mstatus);
        }
        disable_interrupt();

        mstatus & 8 != 0
    }

    unsafe fn release(restore_state: bool) {
        if restore_state {
            enable_interrupt();
        }
    }
}

fn enable_interrupt() {
    compiler_fence(Ordering::SeqCst);

    unsafe {
        asm!("csrsi mstatus, 8");
    }
}

fn disable_interrupt() {
    unsafe {
        asm!("csrci mstatus, 8");
    }

    compiler_fence(Ordering::SeqCst);
}

critical_section::set_impl!(Cs);

fn init_context_switcher() {
    let intpri = unsafe { &*INTPRI::ptr() };
    let matrix = unsafe { &*INTERRUPT_CORE0::ptr() };
    let clic = unsafe { &*CLIC::ptr() };

    let handler = CtxSwitch as *const () as usize;
    assert!(
        handler % 64 == 0,
        "interrupt handler is not 64 byte aligned"
    );

    unsafe {
        SW0_REG = intpri.cpu_intr_from_cpu(0).as_ptr();
        SW0_REG.write_volatile(0);

        // 1. All traps go to CtxSwitch. The low bits (3) select CLIC mode
        asm!("csrw mtvec, {}", in(reg) handler | 3);

        // 2. Interrupt matrix: connect the FROM_CPU_INTR0 source to our CPU line
        matrix
            .core_0_intr_map(Interrupt::FROM_CPU_INTR0 as usize)
            .modify(|_, w| w.map().bits(CTX_SWITCH_LINE as u8));

        // 3. CLIC: 3 level bits, then configure and enable the line
        clic.int_config().modify(|_, w| w.mnlbits().bits(3));
        clic.int_attr(CTX_SWITCH_LINE)
            .modify(|_, w| w.shv().software().trig().positive_level());
        clic.int_ctl(CTX_SWITCH_LINE).write(|w| w.bits(0x1F)); // lowest priority
        clic.int_ie(CTX_SWITCH_LINE).write(|w| w.int_ie().set_bit());

        // 4. Threshold 0 (CSR mintthresh), then enable interrupts globally
        asm!("csrw 0x347, zero");
    }
    //enable_interrupt();
}

struct PortabilityImpl;

impl port::Impl for PortabilityImpl {
    fn switchctx_layout() -> Layout {
        Layout::new::<SwitchCtx>()
    }

    unsafe fn init_switchctx(
        switchctx_ptr: *mut u8,
        stack_ptr: *mut u8,
        _stack_size: usize,
        entry: unsafe extern "C" fn(*mut (), *mut (), *mut (), *mut ()) -> !,
        arg1: *mut (),
        arg2: *mut (),
        arg3: *mut (),
        arg4: *mut (),
    ) {
        let mut gp: u32;
        unsafe {
            asm!("mv {}, gp", out(reg) gp);

            switchctx_ptr.cast::<SwitchCtx>().write(SwitchCtx {
                ra: 0,
                sp: stack_ptr as _,
                gp,
                tp: 0,
                t0: 0,
                t1: 0,
                t2: 0,
                s0: 0,
                s1: 0,
                a0: arg1 as _,
                a1: arg2 as _,
                a2: arg3 as _,
                a3: arg4 as _,
                a4: 0,
                a5: 0,
                a6: 0,
                a7: 0,
                s2: 0,
                s3: 0,
                s4: 0,
                s5: 0,
                s6: 0,
                s7: 0,
                s8: 0,
                s9: 0,
                s10: 0,
                s11: 0,
                t3: 0,
                t4: 0,
                t5: 0,
                t6: 0,
                mepc: entry as _,
                mstatus: INITIAL_MSTATUS,
                _pad: [0; 3],
            });
        }
    }

    unsafe fn drop_switchctx(switchctx_ptr: *mut u8) {
        // Actually a NO-OP, included for correctness
        unsafe {
            switchctx_ptr.cast::<SwitchCtx>().drop_in_place();
        }
    }

    unsafe fn set_global_switchctx(switchctx_ptr: *mut u8) {
        unsafe {
            SWITCHCTX = switchctx_ptr as _;
        }
    }

    fn yield_now() {
        unsafe {
            SW0_REG.write_volatile(1);
        }
    }

    fn kwrite(data: &[u8]) -> usize {
        critical_section::with(|_cs| {
            unsafe {
                let mut channel = {
                    // SAFETY: We are running in an interrupt free section!
                    rtt_target::UpChannel::conjure(0).unwrap()
                };

                channel.write(data)
            }
        })
    }

    fn kread(_data: &mut [u8]) -> usize {
        0
    }

    fn get_time() -> Duration {
        let ms = ticks() / TICKS_PER_MS;
        Duration::from_millis(ms)
    }
}

eva_kernel::set_global_portability_impl!(PortabilityImpl);

unsafe extern "C" fn scheduler_tick() {
    unsafe {
        SW0_REG.write_volatile(0);
        SW0_REG.read_volatile();
        (*esp32c5::SYSTIMER::ptr())
            .int_clr()
            .write(|w| w.target0().clear_bit_by_one());
    }

    // Check interrupt reason
    let (mcause, mepc, mtval): (u32, u32, u32);
    unsafe {
        asm!("csrr {}, mcause", "csrr {}, mepc", "csrr {}, mtval",
             out(reg) mcause, out(reg) mepc, out(reg) mtval);
    }

    if mcause & (1 << 31) == 0 {
        kprintln!(
            "exception {} from {:#x}, reason {:#x}",
            mcause & 0xfff,
            mepc,
            mtval
        );
        panic!()
    }

    if mcause & 0xfff != 0x10 {
        kprintln!("unexpected interrupt cause {:#x} from {:#x}", mcause, mepc);
        panic!();
    }

    unsafe {
        rt::tick();
    }
}
