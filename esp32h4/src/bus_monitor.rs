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
    #[doc = "0x00 - core0 monitor enable configuration register"]
    #[inline(always)]
    pub const fn core_0_montr_ena(self) -> CORE_0_MONTR_ENA {
        unsafe { <CORE_0_MONTR_ENA>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - core0 monitor interrupt status register"]
    #[inline(always)]
    pub const fn core_0_intr_raw(self) -> CORE_0_INTR_RAW {
        unsafe { <CORE_0_INTR_RAW>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - core0 monitor interrupt enable register"]
    #[inline(always)]
    pub const fn core_0_intr_ena(self) -> CORE_0_INTR_ENA {
        unsafe { <CORE_0_INTR_ENA>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - core0 monitor interrupt clear register"]
    #[inline(always)]
    pub const fn core_0_intr_clr(self) -> CORE_0_INTR_CLR {
        unsafe { <CORE_0_INTR_CLR>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Configures lower boundary address of region 0 monitored on Data bus"]
    #[inline(always)]
    pub const fn core_0_area_dram0_0_min(self) -> CORE_0_AREA_DRAM0_0_MIN {
        unsafe { <CORE_0_AREA_DRAM0_0_MIN>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - Configures upper boundary address of region 0 monitored on Data bus"]
    #[inline(always)]
    pub const fn core_0_area_dram0_0_max(self) -> CORE_0_AREA_DRAM0_0_MAX {
        unsafe { <CORE_0_AREA_DRAM0_0_MAX>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - Configures lower boundary address of region 1 monitored on Data bus"]
    #[inline(always)]
    pub const fn core_0_area_dram0_1_min(self) -> CORE_0_AREA_DRAM0_1_MIN {
        unsafe { <CORE_0_AREA_DRAM0_1_MIN>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - Configures upper boundary address of region 1 monitored on Data bus"]
    #[inline(always)]
    pub const fn core_0_area_dram0_1_max(self) -> CORE_0_AREA_DRAM0_1_MAX {
        unsafe { <CORE_0_AREA_DRAM0_1_MAX>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Configures lower boundary address of region 0 monitored on Peripheral bus"]
    #[inline(always)]
    pub const fn core_0_area_pif_0_min(self) -> CORE_0_AREA_PIF_0_MIN {
        unsafe { <CORE_0_AREA_PIF_0_MIN>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - Configures upper boundary address of region 0 monitored on Peripheral bus"]
    #[inline(always)]
    pub const fn core_0_area_pif_0_max(self) -> CORE_0_AREA_PIF_0_MAX {
        unsafe { <CORE_0_AREA_PIF_0_MAX>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Configures lower boundary address of region 1 monitored on Peripheral bus"]
    #[inline(always)]
    pub const fn core_0_area_pif_1_min(self) -> CORE_0_AREA_PIF_1_MIN {
        unsafe { <CORE_0_AREA_PIF_1_MIN>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - Configures upper boundary address of region 1 monitored on Peripheral bus"]
    #[inline(always)]
    pub const fn core_0_area_pif_1_max(self) -> CORE_0_AREA_PIF_1_MAX {
        unsafe { <CORE_0_AREA_PIF_1_MAX>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - Region monitoring HP CPU PC status register"]
    #[inline(always)]
    pub const fn core_0_area_pc(self) -> CORE_0_AREA_PC {
        unsafe { <CORE_0_AREA_PC>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - Region monitoring HP CPU SP status register"]
    #[inline(always)]
    pub const fn core_0_area_sp(self) -> CORE_0_AREA_SP {
        unsafe { <CORE_0_AREA_SP>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - Configures stack monitoring lower boundary address"]
    #[inline(always)]
    pub const fn core_0_sp_min(self) -> CORE_0_SP_MIN {
        unsafe { <CORE_0_SP_MIN>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - Configures stack monitoring upper boundary address"]
    #[inline(always)]
    pub const fn core_0_sp_max(self) -> CORE_0_SP_MAX {
        unsafe { <CORE_0_SP_MAX>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - Stack monitoring HP CPU PC status register"]
    #[inline(always)]
    pub const fn core_0_sp_pc(self) -> CORE_0_SP_PC {
        unsafe { <CORE_0_SP_PC>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - HP CPU PC logging enable register"]
    #[inline(always)]
    pub const fn core_0_rcd_en(self) -> CORE_0_RCD_EN {
        unsafe { <CORE_0_RCD_EN>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - PC logging register"]
    #[inline(always)]
    pub const fn core_0_rcd_pdebugpc(self) -> CORE_0_RCD_PDEBUGPC {
        unsafe { <CORE_0_RCD_PDEBUGPC>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - PC logging register"]
    #[inline(always)]
    pub const fn core_0_rcd_pdebugsp(self) -> CORE_0_RCD_PDEBUGSP {
        unsafe { <CORE_0_RCD_PDEBUGSP>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - exception monitor status register0"]
    #[inline(always)]
    pub const fn core_0_iram0_exception_monitor_0(self) -> CORE_0_IRAM0_EXCEPTION_MONITOR_0 {
        unsafe { <CORE_0_IRAM0_EXCEPTION_MONITOR_0>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - exception monitor status register2"]
    #[inline(always)]
    pub const fn core_0_dram0_exception_monitor_0(self) -> CORE_0_DRAM0_EXCEPTION_MONITOR_0 {
        unsafe { <CORE_0_DRAM0_EXCEPTION_MONITOR_0>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - exception monitor status register3"]
    #[inline(always)]
    pub const fn core_0_dram0_exception_monitor_1(self) -> CORE_0_DRAM0_EXCEPTION_MONITOR_1 {
        unsafe { <CORE_0_DRAM0_EXCEPTION_MONITOR_1>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - exception monitor status register4"]
    #[inline(always)]
    pub const fn core_0_dram0_exception_monitor_2(self) -> CORE_0_DRAM0_EXCEPTION_MONITOR_2 {
        unsafe { <CORE_0_DRAM0_EXCEPTION_MONITOR_2>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - cpu status register"]
    #[inline(always)]
    pub const fn core_0_lastpc_before_exception(self) -> CORE_0_LASTPC_BEFORE_EXCEPTION {
        unsafe { <CORE_0_LASTPC_BEFORE_EXCEPTION>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - cpu status register"]
    #[inline(always)]
    pub const fn core_0_debug_mode(self) -> CORE_0_DEBUG_MODE {
        unsafe { <CORE_0_DEBUG_MODE>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - TRACE lockup cause logging register"]
    #[inline(always)]
    pub const fn core_0_trace_lockup_cause_0(self) -> CORE_0_TRACE_LOCKUP_CAUSE_0 {
        unsafe { <CORE_0_TRACE_LOCKUP_CAUSE_0>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - TRACE lockup tval logging register"]
    #[inline(always)]
    pub const fn core_0_trace_lockup_tval_0(self) -> CORE_0_TRACE_LOCKUP_TVAL_0 {
        unsafe { <CORE_0_TRACE_LOCKUP_TVAL_0>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - TRACE lockup iaddr logging register"]
    #[inline(always)]
    pub const fn core_0_trace_lockup_iaddr_0(self) -> CORE_0_TRACE_LOCKUP_IADDR_0 {
        unsafe { <CORE_0_TRACE_LOCKUP_IADDR_0>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - TRACE lockup priv logging register"]
    #[inline(always)]
    pub const fn core_0_trace_lockup_priv_0(self) -> CORE_0_TRACE_LOCKUP_PRIV_0 {
        unsafe { <CORE_0_TRACE_LOCKUP_PRIV_0>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - TRACE lockup cause logging register"]
    #[inline(always)]
    pub const fn core_0_trace_lockup_cause_1(self) -> CORE_0_TRACE_LOCKUP_CAUSE_1 {
        unsafe { <CORE_0_TRACE_LOCKUP_CAUSE_1>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - TRACE lockup tval logging register"]
    #[inline(always)]
    pub const fn core_0_trace_lockup_tval_1(self) -> CORE_0_TRACE_LOCKUP_TVAL_1 {
        unsafe { <CORE_0_TRACE_LOCKUP_TVAL_1>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - TRACE lockup iaddr logging register"]
    #[inline(always)]
    pub const fn core_0_trace_lockup_iaddr_1(self) -> CORE_0_TRACE_LOCKUP_IADDR_1 {
        unsafe { <CORE_0_TRACE_LOCKUP_IADDR_1>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - TRACE lockup priv logging register"]
    #[inline(always)]
    pub const fn core_0_trace_lockup_priv_1(self) -> CORE_0_TRACE_LOCKUP_PRIV_1 {
        unsafe { <CORE_0_TRACE_LOCKUP_PRIV_1>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - core1 monitor enable configuration register"]
    #[inline(always)]
    pub const fn core_1_montr_ena(self) -> CORE_1_MONTR_ENA {
        unsafe { <CORE_1_MONTR_ENA>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - core1 monitor interrupt status register"]
    #[inline(always)]
    pub const fn core_1_intr_raw(self) -> CORE_1_INTR_RAW {
        unsafe { <CORE_1_INTR_RAW>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - core1 monitor interrupt enable register"]
    #[inline(always)]
    pub const fn core_1_intr_ena(self) -> CORE_1_INTR_ENA {
        unsafe { <CORE_1_INTR_ENA>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - core1 monitor interrupt clear register"]
    #[inline(always)]
    pub const fn core_1_intr_clr(self) -> CORE_1_INTR_CLR {
        unsafe { <CORE_1_INTR_CLR>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - Configures lower boundary address of region 0 monitored on Data bus"]
    #[inline(always)]
    pub const fn core_1_area_dram0_0_min(self) -> CORE_1_AREA_DRAM0_0_MIN {
        unsafe { <CORE_1_AREA_DRAM0_0_MIN>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - Configures upper boundary address of region 0 monitored on Data bus"]
    #[inline(always)]
    pub const fn core_1_area_dram0_0_max(self) -> CORE_1_AREA_DRAM0_0_MAX {
        unsafe { <CORE_1_AREA_DRAM0_0_MAX>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - Configures lower boundary address of region 1 monitored on Data bus"]
    #[inline(always)]
    pub const fn core_1_area_dram0_1_min(self) -> CORE_1_AREA_DRAM0_1_MIN {
        unsafe { <CORE_1_AREA_DRAM0_1_MIN>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - Configures upper boundary address of region 1 monitored on Data bus"]
    #[inline(always)]
    pub const fn core_1_area_dram0_1_max(self) -> CORE_1_AREA_DRAM0_1_MAX {
        unsafe { <CORE_1_AREA_DRAM0_1_MAX>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - Configures lower boundary address of region 0 monitored on Peripheral bus"]
    #[inline(always)]
    pub const fn core_1_area_pif_0_min(self) -> CORE_1_AREA_PIF_0_MIN {
        unsafe { <CORE_1_AREA_PIF_0_MIN>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - Configures upper boundary address of region 0 monitored on Peripheral bus"]
    #[inline(always)]
    pub const fn core_1_area_pif_0_max(self) -> CORE_1_AREA_PIF_0_MAX {
        unsafe { <CORE_1_AREA_PIF_0_MAX>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - Configures lower boundary address of region 1 monitored on Peripheral bus"]
    #[inline(always)]
    pub const fn core_1_area_pif_1_min(self) -> CORE_1_AREA_PIF_1_MIN {
        unsafe { <CORE_1_AREA_PIF_1_MIN>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - Configures upper boundary address of region 1 monitored on Peripheral bus"]
    #[inline(always)]
    pub const fn core_1_area_pif_1_max(self) -> CORE_1_AREA_PIF_1_MAX {
        unsafe { <CORE_1_AREA_PIF_1_MAX>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - Region monitoring HP CPU PC status register"]
    #[inline(always)]
    pub const fn core_1_area_pc(self) -> CORE_1_AREA_PC {
        unsafe { <CORE_1_AREA_PC>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - Region monitoring HP CPU SP status register"]
    #[inline(always)]
    pub const fn core_1_area_sp(self) -> CORE_1_AREA_SP {
        unsafe { <CORE_1_AREA_SP>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - Configures stack monitoring lower boundary address"]
    #[inline(always)]
    pub const fn core_1_sp_min(self) -> CORE_1_SP_MIN {
        unsafe { <CORE_1_SP_MIN>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - Configures stack monitoring upper boundary address"]
    #[inline(always)]
    pub const fn core_1_sp_max(self) -> CORE_1_SP_MAX {
        unsafe { <CORE_1_SP_MAX>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - Stack monitoring HP CPU PC status register"]
    #[inline(always)]
    pub const fn core_1_sp_pc(self) -> CORE_1_SP_PC {
        unsafe { <CORE_1_SP_PC>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - HP CPU PC logging enable register"]
    #[inline(always)]
    pub const fn core_1_rcd_en(self) -> CORE_1_RCD_EN {
        unsafe { <CORE_1_RCD_EN>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd0 - PC logging register"]
    #[inline(always)]
    pub const fn core_1_rcd_pdebugpc(self) -> CORE_1_RCD_PDEBUGPC {
        unsafe { <CORE_1_RCD_PDEBUGPC>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0xd4 - PC logging register"]
    #[inline(always)]
    pub const fn core_1_rcd_pdebugsp(self) -> CORE_1_RCD_PDEBUGSP {
        unsafe { <CORE_1_RCD_PDEBUGSP>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0xd8 - exception monitor status register0"]
    #[inline(always)]
    pub const fn core_1_iram0_exception_monitor_0(self) -> CORE_1_IRAM0_EXCEPTION_MONITOR_0 {
        unsafe { <CORE_1_IRAM0_EXCEPTION_MONITOR_0>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0xdc - exception monitor status register2"]
    #[inline(always)]
    pub const fn core_1_dram0_exception_monitor_0(self) -> CORE_1_DRAM0_EXCEPTION_MONITOR_0 {
        unsafe { <CORE_1_DRAM0_EXCEPTION_MONITOR_0>::from_ptr(self.ptr.wrapping_add(220).cast()) }
    }
    #[doc = "0xe0 - exception monitor status register3"]
    #[inline(always)]
    pub const fn core_1_dram0_exception_monitor_1(self) -> CORE_1_DRAM0_EXCEPTION_MONITOR_1 {
        unsafe { <CORE_1_DRAM0_EXCEPTION_MONITOR_1>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0xe4 - exception monitor status register4"]
    #[inline(always)]
    pub const fn core_1_dram0_exception_monitor_2(self) -> CORE_1_DRAM0_EXCEPTION_MONITOR_2 {
        unsafe { <CORE_1_DRAM0_EXCEPTION_MONITOR_2>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - cpu status register"]
    #[inline(always)]
    pub const fn core_1_lastpc_before_exception(self) -> CORE_1_LASTPC_BEFORE_EXCEPTION {
        unsafe { <CORE_1_LASTPC_BEFORE_EXCEPTION>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xec - cpu status register"]
    #[inline(always)]
    pub const fn core_1_debug_mode(self) -> CORE_1_DEBUG_MODE {
        unsafe { <CORE_1_DEBUG_MODE>::from_ptr(self.ptr.wrapping_add(236).cast()) }
    }
    #[doc = "0xf0 - TRACE lockup cause logging register"]
    #[inline(always)]
    pub const fn core_1_trace_lockup_cause_0(self) -> CORE_1_TRACE_LOCKUP_CAUSE_0 {
        unsafe { <CORE_1_TRACE_LOCKUP_CAUSE_0>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
    #[doc = "0xf4 - TRACE lockup tval logging register"]
    #[inline(always)]
    pub const fn core_1_trace_lockup_tval_0(self) -> CORE_1_TRACE_LOCKUP_TVAL_0 {
        unsafe { <CORE_1_TRACE_LOCKUP_TVAL_0>::from_ptr(self.ptr.wrapping_add(244).cast()) }
    }
    #[doc = "0xf8 - TRACE lockup iaddr logging register"]
    #[inline(always)]
    pub const fn core_1_trace_lockup_iaddr_0(self) -> CORE_1_TRACE_LOCKUP_IADDR_0 {
        unsafe { <CORE_1_TRACE_LOCKUP_IADDR_0>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0xfc - TRACE lockup priv logging register"]
    #[inline(always)]
    pub const fn core_1_trace_lockup_priv_0(self) -> CORE_1_TRACE_LOCKUP_PRIV_0 {
        unsafe { <CORE_1_TRACE_LOCKUP_PRIV_0>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
    #[doc = "0x100 - TRACE lockup cause logging register"]
    #[inline(always)]
    pub const fn core_1_trace_lockup_cause_1(self) -> CORE_1_TRACE_LOCKUP_CAUSE_1 {
        unsafe { <CORE_1_TRACE_LOCKUP_CAUSE_1>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x104 - TRACE lockup tval logging register"]
    #[inline(always)]
    pub const fn core_1_trace_lockup_tval_1(self) -> CORE_1_TRACE_LOCKUP_TVAL_1 {
        unsafe { <CORE_1_TRACE_LOCKUP_TVAL_1>::from_ptr(self.ptr.wrapping_add(260).cast()) }
    }
    #[doc = "0x108 - TRACE lockup iaddr logging register"]
    #[inline(always)]
    pub const fn core_1_trace_lockup_iaddr_1(self) -> CORE_1_TRACE_LOCKUP_IADDR_1 {
        unsafe { <CORE_1_TRACE_LOCKUP_IADDR_1>::from_ptr(self.ptr.wrapping_add(264).cast()) }
    }
    #[doc = "0x10c - TRACE lockup priv logging register"]
    #[inline(always)]
    pub const fn core_1_trace_lockup_priv_1(self) -> CORE_1_TRACE_LOCKUP_PRIV_1 {
        unsafe { <CORE_1_TRACE_LOCKUP_PRIV_1>::from_ptr(self.ptr.wrapping_add(268).cast()) }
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
#[doc = "core0 monitor enable configuration register\n\nRead-write, reset value `0`. Fields: [`R`](core_0_montr_ena::R), [`W`](core_0_montr_ena::W)."]
pub type CORE_0_MONTR_ENA = crate::Reg<core_0_montr_ena::CORE_0_MONTR_ENA_SPEC>;
#[doc = "core0 monitor enable configuration register"]
pub mod core_0_montr_ena;
#[doc = "core0 monitor interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](core_0_intr_raw::R)."]
pub type CORE_0_INTR_RAW = crate::Reg<core_0_intr_raw::CORE_0_INTR_RAW_SPEC>;
#[doc = "core0 monitor interrupt status register"]
pub mod core_0_intr_raw;
#[doc = "core0 monitor interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](core_0_intr_ena::R), [`W`](core_0_intr_ena::W)."]
pub type CORE_0_INTR_ENA = crate::Reg<core_0_intr_ena::CORE_0_INTR_ENA_SPEC>;
#[doc = "core0 monitor interrupt enable register"]
pub mod core_0_intr_ena;
#[doc = "core0 monitor interrupt clear register\n\nWrite-only, reset value `0`. Fields: [`W`](core_0_intr_clr::W)."]
pub type CORE_0_INTR_CLR = crate::Reg<core_0_intr_clr::CORE_0_INTR_CLR_SPEC>;
#[doc = "core0 monitor interrupt clear register"]
pub mod core_0_intr_clr;
#[doc = "Configures lower boundary address of region 0 monitored on Data bus\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](core_0_area_dram0_0_min::R), [`W`](core_0_area_dram0_0_min::W)."]
pub type CORE_0_AREA_DRAM0_0_MIN =
    crate::Reg<core_0_area_dram0_0_min::CORE_0_AREA_DRAM0_0_MIN_SPEC>;
#[doc = "Configures lower boundary address of region 0 monitored on Data bus"]
pub mod core_0_area_dram0_0_min;
#[doc = "Configures upper boundary address of region 0 monitored on Data bus\n\nRead-write, reset value `0`. Fields: [`R`](core_0_area_dram0_0_max::R), [`W`](core_0_area_dram0_0_max::W)."]
pub type CORE_0_AREA_DRAM0_0_MAX =
    crate::Reg<core_0_area_dram0_0_max::CORE_0_AREA_DRAM0_0_MAX_SPEC>;
#[doc = "Configures upper boundary address of region 0 monitored on Data bus"]
pub mod core_0_area_dram0_0_max;
#[doc = "Configures lower boundary address of region 1 monitored on Data bus\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](core_0_area_dram0_1_min::R), [`W`](core_0_area_dram0_1_min::W)."]
pub type CORE_0_AREA_DRAM0_1_MIN =
    crate::Reg<core_0_area_dram0_1_min::CORE_0_AREA_DRAM0_1_MIN_SPEC>;
#[doc = "Configures lower boundary address of region 1 monitored on Data bus"]
pub mod core_0_area_dram0_1_min;
#[doc = "Configures upper boundary address of region 1 monitored on Data bus\n\nRead-write, reset value `0`. Fields: [`R`](core_0_area_dram0_1_max::R), [`W`](core_0_area_dram0_1_max::W)."]
pub type CORE_0_AREA_DRAM0_1_MAX =
    crate::Reg<core_0_area_dram0_1_max::CORE_0_AREA_DRAM0_1_MAX_SPEC>;
#[doc = "Configures upper boundary address of region 1 monitored on Data bus"]
pub mod core_0_area_dram0_1_max;
#[doc = "Configures lower boundary address of region 0 monitored on Peripheral bus\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](core_0_area_pif_0_min::R), [`W`](core_0_area_pif_0_min::W)."]
pub type CORE_0_AREA_PIF_0_MIN = crate::Reg<core_0_area_pif_0_min::CORE_0_AREA_PIF_0_MIN_SPEC>;
#[doc = "Configures lower boundary address of region 0 monitored on Peripheral bus"]
pub mod core_0_area_pif_0_min;
#[doc = "Configures upper boundary address of region 0 monitored on Peripheral bus\n\nRead-write, reset value `0`. Fields: [`R`](core_0_area_pif_0_max::R), [`W`](core_0_area_pif_0_max::W)."]
pub type CORE_0_AREA_PIF_0_MAX = crate::Reg<core_0_area_pif_0_max::CORE_0_AREA_PIF_0_MAX_SPEC>;
#[doc = "Configures upper boundary address of region 0 monitored on Peripheral bus"]
pub mod core_0_area_pif_0_max;
#[doc = "Configures lower boundary address of region 1 monitored on Peripheral bus\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](core_0_area_pif_1_min::R), [`W`](core_0_area_pif_1_min::W)."]
pub type CORE_0_AREA_PIF_1_MIN = crate::Reg<core_0_area_pif_1_min::CORE_0_AREA_PIF_1_MIN_SPEC>;
#[doc = "Configures lower boundary address of region 1 monitored on Peripheral bus"]
pub mod core_0_area_pif_1_min;
#[doc = "Configures upper boundary address of region 1 monitored on Peripheral bus\n\nRead-write, reset value `0`. Fields: [`R`](core_0_area_pif_1_max::R), [`W`](core_0_area_pif_1_max::W)."]
pub type CORE_0_AREA_PIF_1_MAX = crate::Reg<core_0_area_pif_1_max::CORE_0_AREA_PIF_1_MAX_SPEC>;
#[doc = "Configures upper boundary address of region 1 monitored on Peripheral bus"]
pub mod core_0_area_pif_1_max;
#[doc = "Region monitoring HP CPU PC status register\n\nRead-only, reset value `0`. Fields: [`R`](core_0_area_pc::R)."]
pub type CORE_0_AREA_PC = crate::Reg<core_0_area_pc::CORE_0_AREA_PC_SPEC>;
#[doc = "Region monitoring HP CPU PC status register"]
pub mod core_0_area_pc;
#[doc = "Region monitoring HP CPU SP status register\n\nRead-only, reset value `0`. Fields: [`R`](core_0_area_sp::R)."]
pub type CORE_0_AREA_SP = crate::Reg<core_0_area_sp::CORE_0_AREA_SP_SPEC>;
#[doc = "Region monitoring HP CPU SP status register"]
pub mod core_0_area_sp;
#[doc = "Configures stack monitoring lower boundary address\n\nRead-write, reset value `0`. Fields: [`R`](core_0_sp_min::R), [`W`](core_0_sp_min::W)."]
pub type CORE_0_SP_MIN = crate::Reg<core_0_sp_min::CORE_0_SP_MIN_SPEC>;
#[doc = "Configures stack monitoring lower boundary address"]
pub mod core_0_sp_min;
#[doc = "Configures stack monitoring upper boundary address\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](core_0_sp_max::R), [`W`](core_0_sp_max::W)."]
pub type CORE_0_SP_MAX = crate::Reg<core_0_sp_max::CORE_0_SP_MAX_SPEC>;
#[doc = "Configures stack monitoring upper boundary address"]
pub mod core_0_sp_max;
#[doc = "Stack monitoring HP CPU PC status register\n\nRead-only, reset value `0`. Fields: [`R`](core_0_sp_pc::R)."]
pub type CORE_0_SP_PC = crate::Reg<core_0_sp_pc::CORE_0_SP_PC_SPEC>;
#[doc = "Stack monitoring HP CPU PC status register"]
pub mod core_0_sp_pc;
#[doc = "HP CPU PC logging enable register\n\nRead-write, reset value `0`. Fields: [`R`](core_0_rcd_en::R), [`W`](core_0_rcd_en::W)."]
pub type CORE_0_RCD_EN = crate::Reg<core_0_rcd_en::CORE_0_RCD_EN_SPEC>;
#[doc = "HP CPU PC logging enable register"]
pub mod core_0_rcd_en;
#[doc = "PC logging register\n\nRead-only, reset value `0`. Fields: [`R`](core_0_rcd_pdebugpc::R)."]
pub type CORE_0_RCD_PDEBUGPC = crate::Reg<core_0_rcd_pdebugpc::CORE_0_RCD_PDEBUGPC_SPEC>;
#[doc = "PC logging register"]
pub mod core_0_rcd_pdebugpc;
#[doc = "PC logging register\n\nRead-only, reset value `0`. Fields: [`R`](core_0_rcd_pdebugsp::R)."]
pub type CORE_0_RCD_PDEBUGSP = crate::Reg<core_0_rcd_pdebugsp::CORE_0_RCD_PDEBUGSP_SPEC>;
#[doc = "PC logging register"]
pub mod core_0_rcd_pdebugsp;
#[doc = "exception monitor status register0\n\nRead-only, reset value `0`. Fields: [`R`](core_0_iram0_exception_monitor_0::R)."]
pub type CORE_0_IRAM0_EXCEPTION_MONITOR_0 =
    crate::Reg<core_0_iram0_exception_monitor_0::CORE_0_IRAM0_EXCEPTION_MONITOR_0_SPEC>;
#[doc = "exception monitor status register0"]
pub mod core_0_iram0_exception_monitor_0;
#[doc = "exception monitor status register2\n\nRead-only, reset value `0`. Fields: [`R`](core_0_dram0_exception_monitor_0::R)."]
pub type CORE_0_DRAM0_EXCEPTION_MONITOR_0 =
    crate::Reg<core_0_dram0_exception_monitor_0::CORE_0_DRAM0_EXCEPTION_MONITOR_0_SPEC>;
#[doc = "exception monitor status register2"]
pub mod core_0_dram0_exception_monitor_0;
#[doc = "exception monitor status register3\n\nRead-only, reset value `0`. Fields: [`R`](core_0_dram0_exception_monitor_1::R)."]
pub type CORE_0_DRAM0_EXCEPTION_MONITOR_1 =
    crate::Reg<core_0_dram0_exception_monitor_1::CORE_0_DRAM0_EXCEPTION_MONITOR_1_SPEC>;
#[doc = "exception monitor status register3"]
pub mod core_0_dram0_exception_monitor_1;
#[doc = "exception monitor status register4\n\nRead-only, reset value `0`. Fields: [`R`](core_0_dram0_exception_monitor_2::R)."]
pub type CORE_0_DRAM0_EXCEPTION_MONITOR_2 =
    crate::Reg<core_0_dram0_exception_monitor_2::CORE_0_DRAM0_EXCEPTION_MONITOR_2_SPEC>;
#[doc = "exception monitor status register4"]
pub mod core_0_dram0_exception_monitor_2;
#[doc = "cpu status register\n\nRead-only, reset value `0`. Fields: [`R`](core_0_lastpc_before_exception::R)."]
pub type CORE_0_LASTPC_BEFORE_EXCEPTION =
    crate::Reg<core_0_lastpc_before_exception::CORE_0_LASTPC_BEFORE_EXCEPTION_SPEC>;
#[doc = "cpu status register"]
pub mod core_0_lastpc_before_exception;
#[doc = "cpu status register\n\nRead-only, reset value `0`. Fields: [`R`](core_0_debug_mode::R)."]
pub type CORE_0_DEBUG_MODE = crate::Reg<core_0_debug_mode::CORE_0_DEBUG_MODE_SPEC>;
#[doc = "cpu status register"]
pub mod core_0_debug_mode;
#[doc = "TRACE lockup cause logging register\n\nRead-only, reset value `0`. Fields: [`R`](core_0_trace_lockup_cause_0::R)."]
pub type CORE_0_TRACE_LOCKUP_CAUSE_0 =
    crate::Reg<core_0_trace_lockup_cause_0::CORE_0_TRACE_LOCKUP_CAUSE_0_SPEC>;
#[doc = "TRACE lockup cause logging register"]
pub mod core_0_trace_lockup_cause_0;
#[doc = "TRACE lockup tval logging register\n\nRead-only, reset value `0`. Fields: [`R`](core_0_trace_lockup_tval_0::R)."]
pub type CORE_0_TRACE_LOCKUP_TVAL_0 =
    crate::Reg<core_0_trace_lockup_tval_0::CORE_0_TRACE_LOCKUP_TVAL_0_SPEC>;
#[doc = "TRACE lockup tval logging register"]
pub mod core_0_trace_lockup_tval_0;
#[doc = "TRACE lockup iaddr logging register\n\nRead-only, reset value `0`. Fields: [`R`](core_0_trace_lockup_iaddr_0::R)."]
pub type CORE_0_TRACE_LOCKUP_IADDR_0 =
    crate::Reg<core_0_trace_lockup_iaddr_0::CORE_0_TRACE_LOCKUP_IADDR_0_SPEC>;
#[doc = "TRACE lockup iaddr logging register"]
pub mod core_0_trace_lockup_iaddr_0;
#[doc = "TRACE lockup priv logging register\n\nRead-only, reset value `0`. Fields: [`R`](core_0_trace_lockup_priv_0::R)."]
pub type CORE_0_TRACE_LOCKUP_PRIV_0 =
    crate::Reg<core_0_trace_lockup_priv_0::CORE_0_TRACE_LOCKUP_PRIV_0_SPEC>;
#[doc = "TRACE lockup priv logging register"]
pub mod core_0_trace_lockup_priv_0;
#[doc = "TRACE lockup cause logging register\n\nRead-only, reset value `0`. Fields: [`R`](core_0_trace_lockup_cause_1::R)."]
pub type CORE_0_TRACE_LOCKUP_CAUSE_1 =
    crate::Reg<core_0_trace_lockup_cause_1::CORE_0_TRACE_LOCKUP_CAUSE_1_SPEC>;
#[doc = "TRACE lockup cause logging register"]
pub mod core_0_trace_lockup_cause_1;
#[doc = "TRACE lockup tval logging register\n\nRead-only, reset value `0`. Fields: [`R`](core_0_trace_lockup_tval_1::R)."]
pub type CORE_0_TRACE_LOCKUP_TVAL_1 =
    crate::Reg<core_0_trace_lockup_tval_1::CORE_0_TRACE_LOCKUP_TVAL_1_SPEC>;
#[doc = "TRACE lockup tval logging register"]
pub mod core_0_trace_lockup_tval_1;
#[doc = "TRACE lockup iaddr logging register\n\nRead-only, reset value `0`. Fields: [`R`](core_0_trace_lockup_iaddr_1::R)."]
pub type CORE_0_TRACE_LOCKUP_IADDR_1 =
    crate::Reg<core_0_trace_lockup_iaddr_1::CORE_0_TRACE_LOCKUP_IADDR_1_SPEC>;
#[doc = "TRACE lockup iaddr logging register"]
pub mod core_0_trace_lockup_iaddr_1;
#[doc = "TRACE lockup priv logging register\n\nRead-only, reset value `0`. Fields: [`R`](core_0_trace_lockup_priv_1::R)."]
pub type CORE_0_TRACE_LOCKUP_PRIV_1 =
    crate::Reg<core_0_trace_lockup_priv_1::CORE_0_TRACE_LOCKUP_PRIV_1_SPEC>;
#[doc = "TRACE lockup priv logging register"]
pub mod core_0_trace_lockup_priv_1;
#[doc = "core1 monitor enable configuration register\n\nRead-write, reset value `0`. Fields: [`R`](core_1_montr_ena::R), [`W`](core_1_montr_ena::W)."]
pub type CORE_1_MONTR_ENA = crate::Reg<core_1_montr_ena::CORE_1_MONTR_ENA_SPEC>;
#[doc = "core1 monitor enable configuration register"]
pub mod core_1_montr_ena;
#[doc = "core1 monitor interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](core_1_intr_raw::R)."]
pub type CORE_1_INTR_RAW = crate::Reg<core_1_intr_raw::CORE_1_INTR_RAW_SPEC>;
#[doc = "core1 monitor interrupt status register"]
pub mod core_1_intr_raw;
#[doc = "core1 monitor interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](core_1_intr_ena::R), [`W`](core_1_intr_ena::W)."]
pub type CORE_1_INTR_ENA = crate::Reg<core_1_intr_ena::CORE_1_INTR_ENA_SPEC>;
#[doc = "core1 monitor interrupt enable register"]
pub mod core_1_intr_ena;
#[doc = "core1 monitor interrupt clear register\n\nWrite-only, reset value `0`. Fields: [`W`](core_1_intr_clr::W)."]
pub type CORE_1_INTR_CLR = crate::Reg<core_1_intr_clr::CORE_1_INTR_CLR_SPEC>;
#[doc = "core1 monitor interrupt clear register"]
pub mod core_1_intr_clr;
#[doc = "Configures lower boundary address of region 0 monitored on Data bus\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](core_1_area_dram0_0_min::R), [`W`](core_1_area_dram0_0_min::W)."]
pub type CORE_1_AREA_DRAM0_0_MIN =
    crate::Reg<core_1_area_dram0_0_min::CORE_1_AREA_DRAM0_0_MIN_SPEC>;
#[doc = "Configures lower boundary address of region 0 monitored on Data bus"]
pub mod core_1_area_dram0_0_min;
#[doc = "Configures upper boundary address of region 0 monitored on Data bus\n\nRead-write, reset value `0`. Fields: [`R`](core_1_area_dram0_0_max::R), [`W`](core_1_area_dram0_0_max::W)."]
pub type CORE_1_AREA_DRAM0_0_MAX =
    crate::Reg<core_1_area_dram0_0_max::CORE_1_AREA_DRAM0_0_MAX_SPEC>;
#[doc = "Configures upper boundary address of region 0 monitored on Data bus"]
pub mod core_1_area_dram0_0_max;
#[doc = "Configures lower boundary address of region 1 monitored on Data bus\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](core_1_area_dram0_1_min::R), [`W`](core_1_area_dram0_1_min::W)."]
pub type CORE_1_AREA_DRAM0_1_MIN =
    crate::Reg<core_1_area_dram0_1_min::CORE_1_AREA_DRAM0_1_MIN_SPEC>;
#[doc = "Configures lower boundary address of region 1 monitored on Data bus"]
pub mod core_1_area_dram0_1_min;
#[doc = "Configures upper boundary address of region 1 monitored on Data bus\n\nRead-write, reset value `0`. Fields: [`R`](core_1_area_dram0_1_max::R), [`W`](core_1_area_dram0_1_max::W)."]
pub type CORE_1_AREA_DRAM0_1_MAX =
    crate::Reg<core_1_area_dram0_1_max::CORE_1_AREA_DRAM0_1_MAX_SPEC>;
#[doc = "Configures upper boundary address of region 1 monitored on Data bus"]
pub mod core_1_area_dram0_1_max;
#[doc = "Configures lower boundary address of region 0 monitored on Peripheral bus\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](core_1_area_pif_0_min::R), [`W`](core_1_area_pif_0_min::W)."]
pub type CORE_1_AREA_PIF_0_MIN = crate::Reg<core_1_area_pif_0_min::CORE_1_AREA_PIF_0_MIN_SPEC>;
#[doc = "Configures lower boundary address of region 0 monitored on Peripheral bus"]
pub mod core_1_area_pif_0_min;
#[doc = "Configures upper boundary address of region 0 monitored on Peripheral bus\n\nRead-write, reset value `0`. Fields: [`R`](core_1_area_pif_0_max::R), [`W`](core_1_area_pif_0_max::W)."]
pub type CORE_1_AREA_PIF_0_MAX = crate::Reg<core_1_area_pif_0_max::CORE_1_AREA_PIF_0_MAX_SPEC>;
#[doc = "Configures upper boundary address of region 0 monitored on Peripheral bus"]
pub mod core_1_area_pif_0_max;
#[doc = "Configures lower boundary address of region 1 monitored on Peripheral bus\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](core_1_area_pif_1_min::R), [`W`](core_1_area_pif_1_min::W)."]
pub type CORE_1_AREA_PIF_1_MIN = crate::Reg<core_1_area_pif_1_min::CORE_1_AREA_PIF_1_MIN_SPEC>;
#[doc = "Configures lower boundary address of region 1 monitored on Peripheral bus"]
pub mod core_1_area_pif_1_min;
#[doc = "Configures upper boundary address of region 1 monitored on Peripheral bus\n\nRead-write, reset value `0`. Fields: [`R`](core_1_area_pif_1_max::R), [`W`](core_1_area_pif_1_max::W)."]
pub type CORE_1_AREA_PIF_1_MAX = crate::Reg<core_1_area_pif_1_max::CORE_1_AREA_PIF_1_MAX_SPEC>;
#[doc = "Configures upper boundary address of region 1 monitored on Peripheral bus"]
pub mod core_1_area_pif_1_max;
#[doc = "Region monitoring HP CPU PC status register\n\nRead-only, reset value `0`. Fields: [`R`](core_1_area_pc::R)."]
pub type CORE_1_AREA_PC = crate::Reg<core_1_area_pc::CORE_1_AREA_PC_SPEC>;
#[doc = "Region monitoring HP CPU PC status register"]
pub mod core_1_area_pc;
#[doc = "Region monitoring HP CPU SP status register\n\nRead-only, reset value `0`. Fields: [`R`](core_1_area_sp::R)."]
pub type CORE_1_AREA_SP = crate::Reg<core_1_area_sp::CORE_1_AREA_SP_SPEC>;
#[doc = "Region monitoring HP CPU SP status register"]
pub mod core_1_area_sp;
#[doc = "Configures stack monitoring lower boundary address\n\nRead-write, reset value `0`. Fields: [`R`](core_1_sp_min::R), [`W`](core_1_sp_min::W)."]
pub type CORE_1_SP_MIN = crate::Reg<core_1_sp_min::CORE_1_SP_MIN_SPEC>;
#[doc = "Configures stack monitoring lower boundary address"]
pub mod core_1_sp_min;
#[doc = "Configures stack monitoring upper boundary address\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](core_1_sp_max::R), [`W`](core_1_sp_max::W)."]
pub type CORE_1_SP_MAX = crate::Reg<core_1_sp_max::CORE_1_SP_MAX_SPEC>;
#[doc = "Configures stack monitoring upper boundary address"]
pub mod core_1_sp_max;
#[doc = "Stack monitoring HP CPU PC status register\n\nRead-only, reset value `0`. Fields: [`R`](core_1_sp_pc::R)."]
pub type CORE_1_SP_PC = crate::Reg<core_1_sp_pc::CORE_1_SP_PC_SPEC>;
#[doc = "Stack monitoring HP CPU PC status register"]
pub mod core_1_sp_pc;
#[doc = "HP CPU PC logging enable register\n\nRead-write, reset value `0`. Fields: [`R`](core_1_rcd_en::R), [`W`](core_1_rcd_en::W)."]
pub type CORE_1_RCD_EN = crate::Reg<core_1_rcd_en::CORE_1_RCD_EN_SPEC>;
#[doc = "HP CPU PC logging enable register"]
pub mod core_1_rcd_en;
#[doc = "PC logging register\n\nRead-only, reset value `0`. Fields: [`R`](core_1_rcd_pdebugpc::R)."]
pub type CORE_1_RCD_PDEBUGPC = crate::Reg<core_1_rcd_pdebugpc::CORE_1_RCD_PDEBUGPC_SPEC>;
#[doc = "PC logging register"]
pub mod core_1_rcd_pdebugpc;
#[doc = "PC logging register\n\nRead-only, reset value `0`. Fields: [`R`](core_1_rcd_pdebugsp::R)."]
pub type CORE_1_RCD_PDEBUGSP = crate::Reg<core_1_rcd_pdebugsp::CORE_1_RCD_PDEBUGSP_SPEC>;
#[doc = "PC logging register"]
pub mod core_1_rcd_pdebugsp;
#[doc = "exception monitor status register0\n\nRead-only, reset value `0`. Fields: [`R`](core_1_iram0_exception_monitor_0::R)."]
pub type CORE_1_IRAM0_EXCEPTION_MONITOR_0 =
    crate::Reg<core_1_iram0_exception_monitor_0::CORE_1_IRAM0_EXCEPTION_MONITOR_0_SPEC>;
#[doc = "exception monitor status register0"]
pub mod core_1_iram0_exception_monitor_0;
#[doc = "exception monitor status register2\n\nRead-only, reset value `0`. Fields: [`R`](core_1_dram0_exception_monitor_0::R)."]
pub type CORE_1_DRAM0_EXCEPTION_MONITOR_0 =
    crate::Reg<core_1_dram0_exception_monitor_0::CORE_1_DRAM0_EXCEPTION_MONITOR_0_SPEC>;
#[doc = "exception monitor status register2"]
pub mod core_1_dram0_exception_monitor_0;
#[doc = "exception monitor status register3\n\nRead-only, reset value `0`. Fields: [`R`](core_1_dram0_exception_monitor_1::R)."]
pub type CORE_1_DRAM0_EXCEPTION_MONITOR_1 =
    crate::Reg<core_1_dram0_exception_monitor_1::CORE_1_DRAM0_EXCEPTION_MONITOR_1_SPEC>;
#[doc = "exception monitor status register3"]
pub mod core_1_dram0_exception_monitor_1;
#[doc = "exception monitor status register4\n\nRead-only, reset value `0`. Fields: [`R`](core_1_dram0_exception_monitor_2::R)."]
pub type CORE_1_DRAM0_EXCEPTION_MONITOR_2 =
    crate::Reg<core_1_dram0_exception_monitor_2::CORE_1_DRAM0_EXCEPTION_MONITOR_2_SPEC>;
#[doc = "exception monitor status register4"]
pub mod core_1_dram0_exception_monitor_2;
#[doc = "cpu status register\n\nRead-only, reset value `0`. Fields: [`R`](core_1_lastpc_before_exception::R)."]
pub type CORE_1_LASTPC_BEFORE_EXCEPTION =
    crate::Reg<core_1_lastpc_before_exception::CORE_1_LASTPC_BEFORE_EXCEPTION_SPEC>;
#[doc = "cpu status register"]
pub mod core_1_lastpc_before_exception;
#[doc = "cpu status register\n\nRead-only, reset value `0`. Fields: [`R`](core_1_debug_mode::R)."]
pub type CORE_1_DEBUG_MODE = crate::Reg<core_1_debug_mode::CORE_1_DEBUG_MODE_SPEC>;
#[doc = "cpu status register"]
pub mod core_1_debug_mode;
#[doc = "TRACE lockup cause logging register\n\nRead-only, reset value `0`. Fields: [`R`](core_1_trace_lockup_cause_0::R)."]
pub type CORE_1_TRACE_LOCKUP_CAUSE_0 =
    crate::Reg<core_1_trace_lockup_cause_0::CORE_1_TRACE_LOCKUP_CAUSE_0_SPEC>;
#[doc = "TRACE lockup cause logging register"]
pub mod core_1_trace_lockup_cause_0;
#[doc = "TRACE lockup tval logging register\n\nRead-only, reset value `0`. Fields: [`R`](core_1_trace_lockup_tval_0::R)."]
pub type CORE_1_TRACE_LOCKUP_TVAL_0 =
    crate::Reg<core_1_trace_lockup_tval_0::CORE_1_TRACE_LOCKUP_TVAL_0_SPEC>;
#[doc = "TRACE lockup tval logging register"]
pub mod core_1_trace_lockup_tval_0;
#[doc = "TRACE lockup iaddr logging register\n\nRead-only, reset value `0`. Fields: [`R`](core_1_trace_lockup_iaddr_0::R)."]
pub type CORE_1_TRACE_LOCKUP_IADDR_0 =
    crate::Reg<core_1_trace_lockup_iaddr_0::CORE_1_TRACE_LOCKUP_IADDR_0_SPEC>;
#[doc = "TRACE lockup iaddr logging register"]
pub mod core_1_trace_lockup_iaddr_0;
#[doc = "TRACE lockup priv logging register\n\nRead-only, reset value `0`. Fields: [`R`](core_1_trace_lockup_priv_0::R)."]
pub type CORE_1_TRACE_LOCKUP_PRIV_0 =
    crate::Reg<core_1_trace_lockup_priv_0::CORE_1_TRACE_LOCKUP_PRIV_0_SPEC>;
#[doc = "TRACE lockup priv logging register"]
pub mod core_1_trace_lockup_priv_0;
#[doc = "TRACE lockup cause logging register\n\nRead-only, reset value `0`. Fields: [`R`](core_1_trace_lockup_cause_1::R)."]
pub type CORE_1_TRACE_LOCKUP_CAUSE_1 =
    crate::Reg<core_1_trace_lockup_cause_1::CORE_1_TRACE_LOCKUP_CAUSE_1_SPEC>;
#[doc = "TRACE lockup cause logging register"]
pub mod core_1_trace_lockup_cause_1;
#[doc = "TRACE lockup tval logging register\n\nRead-only, reset value `0`. Fields: [`R`](core_1_trace_lockup_tval_1::R)."]
pub type CORE_1_TRACE_LOCKUP_TVAL_1 =
    crate::Reg<core_1_trace_lockup_tval_1::CORE_1_TRACE_LOCKUP_TVAL_1_SPEC>;
#[doc = "TRACE lockup tval logging register"]
pub mod core_1_trace_lockup_tval_1;
#[doc = "TRACE lockup iaddr logging register\n\nRead-only, reset value `0`. Fields: [`R`](core_1_trace_lockup_iaddr_1::R)."]
pub type CORE_1_TRACE_LOCKUP_IADDR_1 =
    crate::Reg<core_1_trace_lockup_iaddr_1::CORE_1_TRACE_LOCKUP_IADDR_1_SPEC>;
#[doc = "TRACE lockup iaddr logging register"]
pub mod core_1_trace_lockup_iaddr_1;
#[doc = "TRACE lockup priv logging register\n\nRead-only, reset value `0`. Fields: [`R`](core_1_trace_lockup_priv_1::R)."]
pub type CORE_1_TRACE_LOCKUP_PRIV_1 =
    crate::Reg<core_1_trace_lockup_priv_1::CORE_1_TRACE_LOCKUP_PRIV_1_SPEC>;
#[doc = "TRACE lockup priv logging register"]
pub mod core_1_trace_lockup_priv_1;
#[doc = "exception monitor status register\n\nRead-write, reset value `0`. Fields: [`R`](core_x_iram0_dram0_exception_monitor_0::R), [`W`](core_x_iram0_dram0_exception_monitor_0::W)."]
pub type CORE_X_IRAM0_DRAM0_EXCEPTION_MONITOR_0 =
    crate::Reg<core_x_iram0_dram0_exception_monitor_0::CORE_X_IRAM0_DRAM0_EXCEPTION_MONITOR_0_SPEC>;
#[doc = "exception monitor status register"]
pub mod core_x_iram0_dram0_exception_monitor_0;
#[doc = "Register clock control\n\nRead-write, reset value `0x01`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "Register clock control"]
pub mod clock_gate;
pub use crate::dma::{date, DATE};
