#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ptr: *mut u8,
}
unsafe impl Send for RegisterBlock {}
impl RegisterBlock {
    #[doc = "Creates a register block accessor for the given address.\n\n# Safety\n\n`ptr` must point to a register block of this type."]
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr.cast() }
    }
    #[doc = r" Returns the address of the register block."]
    #[inline(always)]
    pub const fn as_ptr(self) -> *mut () {
        self.ptr.cast()
    }
    #[doc = "0x00..0x110 - Cluster CPU%s, containing CORE_?_MONTR_ENA, CORE_?_INTR_RAW, CORE_?_INTR_ENA, CORE_?_INTR_CLR, CORE_?_AREA_DRAM0_0_MIN, CORE_?_AREA_DRAM0_0_MAX, CORE_?_AREA_DRAM0_1_MIN, CORE_?_AREA_DRAM0_1_MAX, CORE_?_AREA_PIF_0_MIN, CORE_?_AREA_PIF_0_MAX, CORE_?_AREA_PIF_1_MIN, CORE_?_AREA_PIF_1_MAX, CORE_?_AREA_PC, CORE_?_AREA_SP, CORE_?_SP_MIN, CORE_?_SP_MAX, CORE_?_SP_PC, CORE_?_RCD_EN, CORE_?_RCD_PDEBUGPC, CORE_?_RCD_PDEBUGSP, CORE_?_IRAM0_EXCEPTION_MONITOR_0, CORE_?_DRAM0_EXCEPTION_MONITOR_0, CORE_?_DRAM0_EXCEPTION_MONITOR_1, CORE_?_DRAM0_EXCEPTION_MONITOR_2, CORE_?_LASTPC_BEFORE_EXCEPTION, CORE_?_DEBUG_MODE, CORE_?_TRACE_LOCKUP_CAUSE_0, CORE_?_TRACE_LOCKUP_TVAL_0, CORE_?_TRACE_LOCKUP_IADDR_0, CORE_?_TRACE_LOCKUP_PRIV_0, CORE_?_TRACE_LOCKUP_CAUSE_1, CORE_?_TRACE_LOCKUP_TVAL_1, CORE_?_TRACE_LOCKUP_IADDR_1, CORE_?_TRACE_LOCKUP_PRIV_1"]
    #[inline(always)]
    pub const fn cpu(self, n: usize) -> CPU {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <CPU>::from_ptr(self.ptr.wrapping_add(0 + n * 136).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x110 - Cluster CPU%s, containing CORE_?_MONTR_ENA, CORE_?_INTR_RAW, CORE_?_INTR_ENA, CORE_?_INTR_CLR, CORE_?_AREA_DRAM0_0_MIN, CORE_?_AREA_DRAM0_0_MAX, CORE_?_AREA_DRAM0_1_MIN, CORE_?_AREA_DRAM0_1_MAX, CORE_?_AREA_PIF_0_MIN, CORE_?_AREA_PIF_0_MAX, CORE_?_AREA_PIF_1_MIN, CORE_?_AREA_PIF_1_MAX, CORE_?_AREA_PC, CORE_?_AREA_SP, CORE_?_SP_MIN, CORE_?_SP_MAX, CORE_?_SP_PC, CORE_?_RCD_EN, CORE_?_RCD_PDEBUGPC, CORE_?_RCD_PDEBUGSP, CORE_?_IRAM0_EXCEPTION_MONITOR_0, CORE_?_DRAM0_EXCEPTION_MONITOR_0, CORE_?_DRAM0_EXCEPTION_MONITOR_1, CORE_?_DRAM0_EXCEPTION_MONITOR_2, CORE_?_LASTPC_BEFORE_EXCEPTION, CORE_?_DEBUG_MODE, CORE_?_TRACE_LOCKUP_CAUSE_0, CORE_?_TRACE_LOCKUP_TVAL_0, CORE_?_TRACE_LOCKUP_IADDR_0, CORE_?_TRACE_LOCKUP_PRIV_0, CORE_?_TRACE_LOCKUP_CAUSE_1, CORE_?_TRACE_LOCKUP_TVAL_1, CORE_?_TRACE_LOCKUP_IADDR_1, CORE_?_TRACE_LOCKUP_PRIV_1"]
    #[inline(always)]
    pub fn cpu_iter(self) -> crate::ArrayIter<CPU> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 136, 2) }
    }
    #[doc = "0x110 - exception monitor status register"]
    #[inline(always)]
    pub const fn core_x_iram0_dram0_exception_monitor_0(
        self,
    ) -> CORE_X_IRAM0_DRAM0_EXCEPTION_MONITOR_0 {
        unsafe {
            <CORE_X_IRAM0_DRAM0_EXCEPTION_MONITOR_0>::from_ptr(self.ptr.wrapping_add(272).cast())
        }
    }
    #[doc = "0x114 - Register clock control"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(276).cast()) }
    }
    #[doc = "0x3fc - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "Cluster CPU%s, containing CORE_?_MONTR_ENA, CORE_?_INTR_RAW, CORE_?_INTR_ENA, CORE_?_INTR_CLR, CORE_?_AREA_DRAM0_0_MIN, CORE_?_AREA_DRAM0_0_MAX, CORE_?_AREA_DRAM0_1_MIN, CORE_?_AREA_DRAM0_1_MAX, CORE_?_AREA_PIF_0_MIN, CORE_?_AREA_PIF_0_MAX, CORE_?_AREA_PIF_1_MIN, CORE_?_AREA_PIF_1_MAX, CORE_?_AREA_PC, CORE_?_AREA_SP, CORE_?_SP_MIN, CORE_?_SP_MAX, CORE_?_SP_PC, CORE_?_RCD_EN, CORE_?_RCD_PDEBUGPC, CORE_?_RCD_PDEBUGSP, CORE_?_IRAM0_EXCEPTION_MONITOR_0, CORE_?_DRAM0_EXCEPTION_MONITOR_0, CORE_?_DRAM0_EXCEPTION_MONITOR_1, CORE_?_DRAM0_EXCEPTION_MONITOR_2, CORE_?_LASTPC_BEFORE_EXCEPTION, CORE_?_DEBUG_MODE, CORE_?_TRACE_LOCKUP_CAUSE_0, CORE_?_TRACE_LOCKUP_TVAL_0, CORE_?_TRACE_LOCKUP_IADDR_0, CORE_?_TRACE_LOCKUP_PRIV_0, CORE_?_TRACE_LOCKUP_CAUSE_1, CORE_?_TRACE_LOCKUP_TVAL_1, CORE_?_TRACE_LOCKUP_IADDR_1, CORE_?_TRACE_LOCKUP_PRIV_1"]
pub use self::cpu::CPU;
#[doc = r"Cluster"]
#[doc = "Cluster CPU%s, containing CORE_?_MONTR_ENA, CORE_?_INTR_RAW, CORE_?_INTR_ENA, CORE_?_INTR_CLR, CORE_?_AREA_DRAM0_0_MIN, CORE_?_AREA_DRAM0_0_MAX, CORE_?_AREA_DRAM0_1_MIN, CORE_?_AREA_DRAM0_1_MAX, CORE_?_AREA_PIF_0_MIN, CORE_?_AREA_PIF_0_MAX, CORE_?_AREA_PIF_1_MIN, CORE_?_AREA_PIF_1_MAX, CORE_?_AREA_PC, CORE_?_AREA_SP, CORE_?_SP_MIN, CORE_?_SP_MAX, CORE_?_SP_PC, CORE_?_RCD_EN, CORE_?_RCD_PDEBUGPC, CORE_?_RCD_PDEBUGSP, CORE_?_IRAM0_EXCEPTION_MONITOR_0, CORE_?_DRAM0_EXCEPTION_MONITOR_0, CORE_?_DRAM0_EXCEPTION_MONITOR_1, CORE_?_DRAM0_EXCEPTION_MONITOR_2, CORE_?_LASTPC_BEFORE_EXCEPTION, CORE_?_DEBUG_MODE, CORE_?_TRACE_LOCKUP_CAUSE_0, CORE_?_TRACE_LOCKUP_TVAL_0, CORE_?_TRACE_LOCKUP_IADDR_0, CORE_?_TRACE_LOCKUP_PRIV_0, CORE_?_TRACE_LOCKUP_CAUSE_1, CORE_?_TRACE_LOCKUP_TVAL_1, CORE_?_TRACE_LOCKUP_IADDR_1, CORE_?_TRACE_LOCKUP_PRIV_1"]
pub mod cpu;
#[doc = "exception monitor status register\n\nRead-write, reset value `0`. Fields: [`R`](core_x_iram0_dram0_exception_monitor_0::R), [`W`](core_x_iram0_dram0_exception_monitor_0::W)."]
pub type CORE_X_IRAM0_DRAM0_EXCEPTION_MONITOR_0 =
    crate::Reg<core_x_iram0_dram0_exception_monitor_0::CORE_X_IRAM0_DRAM0_EXCEPTION_MONITOR_0_SPEC>;
#[doc = "exception monitor status register"]
pub mod core_x_iram0_dram0_exception_monitor_0;
#[doc = "Register clock control\n\nRead-write, reset value `0x01`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "Register clock control"]
pub mod clock_gate;
#[doc = "Version control register\n\nRead-write, reset value `0x0210_9130`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "Version control register"]
pub mod date;
