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
    pub const fn core_0_intr_ena(self) -> CORE_0_INTR_ENA {
        unsafe { <CORE_0_INTR_ENA>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - core0 monitor interrupt status register"]
    #[inline(always)]
    pub const fn core_0_intr_raw(self) -> CORE_0_INTR_RAW {
        unsafe { <CORE_0_INTR_RAW>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - core0 monitor interrupt enable register"]
    #[inline(always)]
    pub const fn core_0_intr_rls(self) -> CORE_0_INTR_RLS {
        unsafe { <CORE_0_INTR_RLS>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - core0 monitor interrupt clr register"]
    #[inline(always)]
    pub const fn core_0_intr_clr(self) -> CORE_0_INTR_CLR {
        unsafe { <CORE_0_INTR_CLR>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - core0 dram0 region0 addr configuration register"]
    #[inline(always)]
    pub const fn core_0_area_dram0_0_min(self) -> CORE_0_AREA_DRAM0_0_MIN {
        unsafe { <CORE_0_AREA_DRAM0_0_MIN>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - core0 dram0 region0 addr configuration register"]
    #[inline(always)]
    pub const fn core_0_area_dram0_0_max(self) -> CORE_0_AREA_DRAM0_0_MAX {
        unsafe { <CORE_0_AREA_DRAM0_0_MAX>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - core0 dram0 region1 addr configuration register"]
    #[inline(always)]
    pub const fn core_0_area_dram0_1_min(self) -> CORE_0_AREA_DRAM0_1_MIN {
        unsafe { <CORE_0_AREA_DRAM0_1_MIN>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - core0 dram0 region1 addr configuration register"]
    #[inline(always)]
    pub const fn core_0_area_dram0_1_max(self) -> CORE_0_AREA_DRAM0_1_MAX {
        unsafe { <CORE_0_AREA_DRAM0_1_MAX>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - core0 PIF region0 addr configuration register"]
    #[inline(always)]
    pub const fn core_0_area_pif_0_min(self) -> CORE_0_AREA_PIF_0_MIN {
        unsafe { <CORE_0_AREA_PIF_0_MIN>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - core0 PIF region0 addr configuration register"]
    #[inline(always)]
    pub const fn core_0_area_pif_0_max(self) -> CORE_0_AREA_PIF_0_MAX {
        unsafe { <CORE_0_AREA_PIF_0_MAX>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - core0 PIF region1 addr configuration register"]
    #[inline(always)]
    pub const fn core_0_area_pif_1_min(self) -> CORE_0_AREA_PIF_1_MIN {
        unsafe { <CORE_0_AREA_PIF_1_MIN>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - core0 PIF region1 addr configuration register"]
    #[inline(always)]
    pub const fn core_0_area_pif_1_max(self) -> CORE_0_AREA_PIF_1_MAX {
        unsafe { <CORE_0_AREA_PIF_1_MAX>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - core0 area pc status register"]
    #[inline(always)]
    pub const fn core_0_area_pc(self) -> CORE_0_AREA_PC {
        unsafe { <CORE_0_AREA_PC>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - core0 area sp status register"]
    #[inline(always)]
    pub const fn core_0_area_sp(self) -> CORE_0_AREA_SP {
        unsafe { <CORE_0_AREA_SP>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - stack min value"]
    #[inline(always)]
    pub const fn core_0_sp_min(self) -> CORE_0_SP_MIN {
        unsafe { <CORE_0_SP_MIN>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - stack max value"]
    #[inline(always)]
    pub const fn core_0_sp_max(self) -> CORE_0_SP_MAX {
        unsafe { <CORE_0_SP_MAX>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - stack monitor pc status register"]
    #[inline(always)]
    pub const fn core_0_sp_pc(self) -> CORE_0_SP_PC {
        unsafe { <CORE_0_SP_PC>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - record enable configuration register"]
    #[inline(always)]
    pub const fn core_0_rcd_en(self) -> CORE_0_RCD_EN {
        unsafe { <CORE_0_RCD_EN>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - record status regsiter"]
    #[inline(always)]
    pub const fn core_0_rcd_pdebugpc(self) -> CORE_0_RCD_PDEBUGPC {
        unsafe { <CORE_0_RCD_PDEBUGPC>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - record status regsiter"]
    #[inline(always)]
    pub const fn core_0_rcd_pdebugsp(self) -> CORE_0_RCD_PDEBUGSP {
        unsafe { <CORE_0_RCD_PDEBUGSP>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - exception monitor status register0"]
    #[inline(always)]
    pub const fn core_0_iram0_exception_monitor_0(self) -> CORE_0_IRAM0_EXCEPTION_MONITOR_0 {
        unsafe { <CORE_0_IRAM0_EXCEPTION_MONITOR_0>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - exception monitor status register1"]
    #[inline(always)]
    pub const fn core_0_iram0_exception_monitor_1(self) -> CORE_0_IRAM0_EXCEPTION_MONITOR_1 {
        unsafe { <CORE_0_IRAM0_EXCEPTION_MONITOR_1>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - exception monitor status register2"]
    #[inline(always)]
    pub const fn core_0_dram0_exception_monitor_0(self) -> CORE_0_DRAM0_EXCEPTION_MONITOR_0 {
        unsafe { <CORE_0_DRAM0_EXCEPTION_MONITOR_0>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - exception monitor status register3"]
    #[inline(always)]
    pub const fn core_0_dram0_exception_monitor_1(self) -> CORE_0_DRAM0_EXCEPTION_MONITOR_1 {
        unsafe { <CORE_0_DRAM0_EXCEPTION_MONITOR_1>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - exception monitor status register4"]
    #[inline(always)]
    pub const fn core_0_dram0_exception_monitor_2(self) -> CORE_0_DRAM0_EXCEPTION_MONITOR_2 {
        unsafe { <CORE_0_DRAM0_EXCEPTION_MONITOR_2>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - exception monitor status register5"]
    #[inline(always)]
    pub const fn core_0_dram0_exception_monitor_3(self) -> CORE_0_DRAM0_EXCEPTION_MONITOR_3 {
        unsafe { <CORE_0_DRAM0_EXCEPTION_MONITOR_3>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - exception monitor status register6"]
    #[inline(always)]
    pub const fn core_0_dram0_exception_monitor_4(self) -> CORE_0_DRAM0_EXCEPTION_MONITOR_4 {
        unsafe { <CORE_0_DRAM0_EXCEPTION_MONITOR_4>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - exception monitor status register7"]
    #[inline(always)]
    pub const fn core_0_dram0_exception_monitor_5(self) -> CORE_0_DRAM0_EXCEPTION_MONITOR_5 {
        unsafe { <CORE_0_DRAM0_EXCEPTION_MONITOR_5>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - cpu status register"]
    #[inline(always)]
    pub const fn core_0_lastpc_before_exception(self) -> CORE_0_LASTPC_BEFORE_EXCEPTION {
        unsafe { <CORE_0_LASTPC_BEFORE_EXCEPTION>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - cpu status register"]
    #[inline(always)]
    pub const fn core_0_debug_mode(self) -> CORE_0_DEBUG_MODE {
        unsafe { <CORE_0_DEBUG_MODE>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x80 - core1 monitor enable configuration register"]
    #[inline(always)]
    pub const fn core_1_intr_ena(self) -> CORE_1_INTR_ENA {
        unsafe { <CORE_1_INTR_ENA>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - core1 monitor interrupt status register"]
    #[inline(always)]
    pub const fn core_1_intr_raw(self) -> CORE_1_INTR_RAW {
        unsafe { <CORE_1_INTR_RAW>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - core1 monitor interrupt enable register"]
    #[inline(always)]
    pub const fn core_1_intr_rls(self) -> CORE_1_INTR_RLS {
        unsafe { <CORE_1_INTR_RLS>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - core1 monitor interrupt clr register"]
    #[inline(always)]
    pub const fn core_1_intr_clr(self) -> CORE_1_INTR_CLR {
        unsafe { <CORE_1_INTR_CLR>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - core1 dram0 region0 addr configuration register"]
    #[inline(always)]
    pub const fn core_1_area_dram0_0_min(self) -> CORE_1_AREA_DRAM0_0_MIN {
        unsafe { <CORE_1_AREA_DRAM0_0_MIN>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - core1 dram0 region0 addr configuration register"]
    #[inline(always)]
    pub const fn core_1_area_dram0_0_max(self) -> CORE_1_AREA_DRAM0_0_MAX {
        unsafe { <CORE_1_AREA_DRAM0_0_MAX>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - core1 dram0 region1 addr configuration register"]
    #[inline(always)]
    pub const fn core_1_area_dram0_1_min(self) -> CORE_1_AREA_DRAM0_1_MIN {
        unsafe { <CORE_1_AREA_DRAM0_1_MIN>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - core1 dram0 region1 addr configuration register"]
    #[inline(always)]
    pub const fn core_1_area_dram0_1_max(self) -> CORE_1_AREA_DRAM0_1_MAX {
        unsafe { <CORE_1_AREA_DRAM0_1_MAX>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - core1 PIF region0 addr configuration register"]
    #[inline(always)]
    pub const fn core_1_area_pif_0_min(self) -> CORE_1_AREA_PIF_0_MIN {
        unsafe { <CORE_1_AREA_PIF_0_MIN>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - core1 PIF region0 addr configuration register"]
    #[inline(always)]
    pub const fn core_1_area_pif_0_max(self) -> CORE_1_AREA_PIF_0_MAX {
        unsafe { <CORE_1_AREA_PIF_0_MAX>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - core1 PIF region1 addr configuration register"]
    #[inline(always)]
    pub const fn core_1_area_pif_1_min(self) -> CORE_1_AREA_PIF_1_MIN {
        unsafe { <CORE_1_AREA_PIF_1_MIN>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - core1 PIF region1 addr configuration register"]
    #[inline(always)]
    pub const fn core_1_area_pif_1_max(self) -> CORE_1_AREA_PIF_1_MAX {
        unsafe { <CORE_1_AREA_PIF_1_MAX>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - core1 area pc status register"]
    #[inline(always)]
    pub const fn core_1_area_pc(self) -> CORE_1_AREA_PC {
        unsafe { <CORE_1_AREA_PC>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - core1 area sp status register"]
    #[inline(always)]
    pub const fn core_1_area_sp(self) -> CORE_1_AREA_SP {
        unsafe { <CORE_1_AREA_SP>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - stack min value"]
    #[inline(always)]
    pub const fn core_1_sp_min(self) -> CORE_1_SP_MIN {
        unsafe { <CORE_1_SP_MIN>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - stack max value"]
    #[inline(always)]
    pub const fn core_1_sp_max(self) -> CORE_1_SP_MAX {
        unsafe { <CORE_1_SP_MAX>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - stack monitor pc status register"]
    #[inline(always)]
    pub const fn core_1_sp_pc(self) -> CORE_1_SP_PC {
        unsafe { <CORE_1_SP_PC>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - record enable configuration register"]
    #[inline(always)]
    pub const fn core_1_rcd_en(self) -> CORE_1_RCD_EN {
        unsafe { <CORE_1_RCD_EN>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - record status regsiter"]
    #[inline(always)]
    pub const fn core_1_rcd_pdebugpc(self) -> CORE_1_RCD_PDEBUGPC {
        unsafe { <CORE_1_RCD_PDEBUGPC>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - record status regsiter"]
    #[inline(always)]
    pub const fn core_1_rcd_pdebugsp(self) -> CORE_1_RCD_PDEBUGSP {
        unsafe { <CORE_1_RCD_PDEBUGSP>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd0 - exception monitor status register0"]
    #[inline(always)]
    pub const fn core_1_iram0_exception_monitor_0(self) -> CORE_1_IRAM0_EXCEPTION_MONITOR_0 {
        unsafe { <CORE_1_IRAM0_EXCEPTION_MONITOR_0>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0xd4 - exception monitor status register1"]
    #[inline(always)]
    pub const fn core_1_iram0_exception_monitor_1(self) -> CORE_1_IRAM0_EXCEPTION_MONITOR_1 {
        unsafe { <CORE_1_IRAM0_EXCEPTION_MONITOR_1>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0xd8 - exception monitor status register2"]
    #[inline(always)]
    pub const fn core_1_dram0_exception_monitor_0(self) -> CORE_1_DRAM0_EXCEPTION_MONITOR_0 {
        unsafe { <CORE_1_DRAM0_EXCEPTION_MONITOR_0>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0xdc - exception monitor status register3"]
    #[inline(always)]
    pub const fn core_1_dram0_exception_monitor_1(self) -> CORE_1_DRAM0_EXCEPTION_MONITOR_1 {
        unsafe { <CORE_1_DRAM0_EXCEPTION_MONITOR_1>::from_ptr(self.ptr.wrapping_add(220).cast()) }
    }
    #[doc = "0xe0 - exception monitor status register4"]
    #[inline(always)]
    pub const fn core_1_dram0_exception_monitor_2(self) -> CORE_1_DRAM0_EXCEPTION_MONITOR_2 {
        unsafe { <CORE_1_DRAM0_EXCEPTION_MONITOR_2>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0xe4 - exception monitor status register5"]
    #[inline(always)]
    pub const fn core_1_dram0_exception_monitor_3(self) -> CORE_1_DRAM0_EXCEPTION_MONITOR_3 {
        unsafe { <CORE_1_DRAM0_EXCEPTION_MONITOR_3>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - exception monitor status register6"]
    #[inline(always)]
    pub const fn core_1_dram0_exception_monitor_4(self) -> CORE_1_DRAM0_EXCEPTION_MONITOR_4 {
        unsafe { <CORE_1_DRAM0_EXCEPTION_MONITOR_4>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xec - exception monitor status register7"]
    #[inline(always)]
    pub const fn core_1_dram0_exception_monitor_5(self) -> CORE_1_DRAM0_EXCEPTION_MONITOR_5 {
        unsafe { <CORE_1_DRAM0_EXCEPTION_MONITOR_5>::from_ptr(self.ptr.wrapping_add(236).cast()) }
    }
    #[doc = "0xf0 - cpu status register"]
    #[inline(always)]
    pub const fn core_1_lastpc_before_exception(self) -> CORE_1_LASTPC_BEFORE_EXCEPTION {
        unsafe { <CORE_1_LASTPC_BEFORE_EXCEPTION>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
    #[doc = "0xf4 - cpu status register"]
    #[inline(always)]
    pub const fn core_1_debug_mode(self) -> CORE_1_DEBUG_MODE {
        unsafe { <CORE_1_DEBUG_MODE>::from_ptr(self.ptr.wrapping_add(244).cast()) }
    }
    #[doc = "0x100 - exception monitor status register6"]
    #[inline(always)]
    pub const fn core_x_iram0_dram0_exception_monitor_0(
        self,
    ) -> CORE_X_IRAM0_DRAM0_EXCEPTION_MONITOR_0 {
        unsafe {
            <CORE_X_IRAM0_DRAM0_EXCEPTION_MONITOR_0>::from_ptr(self.ptr.wrapping_add(256).cast())
        }
    }
    #[doc = "0x104 - exception monitor status register7"]
    #[inline(always)]
    pub const fn core_x_iram0_dram0_exception_monitor_1(
        self,
    ) -> CORE_X_IRAM0_DRAM0_EXCEPTION_MONITOR_1 {
        unsafe {
            <CORE_X_IRAM0_DRAM0_EXCEPTION_MONITOR_1>::from_ptr(self.ptr.wrapping_add(260).cast())
        }
    }
    #[doc = "0x108 - clock register"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(264).cast()) }
    }
    #[doc = "0x3fc - version register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "core0 monitor enable configuration register\n\nRead-write, reset value `0`. Fields: [`R`](core_0_intr_ena::R), [`W`](core_0_intr_ena::W)."]
pub type CORE_0_INTR_ENA = crate::Reg<core_0_intr_ena::CORE_0_INTR_ENA_SPEC>;
#[doc = "core0 monitor enable configuration register"]
pub mod core_0_intr_ena;
#[doc = "core0 monitor interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](core_0_intr_raw::R)."]
pub type CORE_0_INTR_RAW = crate::Reg<core_0_intr_raw::CORE_0_INTR_RAW_SPEC>;
#[doc = "core0 monitor interrupt status register"]
pub mod core_0_intr_raw;
#[doc = "core0 monitor interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](core_0_intr_rls::R), [`W`](core_0_intr_rls::W)."]
pub type CORE_0_INTR_RLS = crate::Reg<core_0_intr_rls::CORE_0_INTR_RLS_SPEC>;
#[doc = "core0 monitor interrupt enable register"]
pub mod core_0_intr_rls;
#[doc = "core0 monitor interrupt clr register\n\nWrite-only, reset value `0`. Fields: [`W`](core_0_intr_clr::W)."]
pub type CORE_0_INTR_CLR = crate::Reg<core_0_intr_clr::CORE_0_INTR_CLR_SPEC>;
#[doc = "core0 monitor interrupt clr register"]
pub mod core_0_intr_clr;
#[doc = "core0 dram0 region0 addr configuration register\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](core_0_area_dram0_0_min::R), [`W`](core_0_area_dram0_0_min::W)."]
pub type CORE_0_AREA_DRAM0_0_MIN =
    crate::Reg<core_0_area_dram0_0_min::CORE_0_AREA_DRAM0_0_MIN_SPEC>;
#[doc = "core0 dram0 region0 addr configuration register"]
pub mod core_0_area_dram0_0_min;
#[doc = "core0 dram0 region0 addr configuration register\n\nRead-write, reset value `0`. Fields: [`R`](core_0_area_dram0_0_max::R), [`W`](core_0_area_dram0_0_max::W)."]
pub type CORE_0_AREA_DRAM0_0_MAX =
    crate::Reg<core_0_area_dram0_0_max::CORE_0_AREA_DRAM0_0_MAX_SPEC>;
#[doc = "core0 dram0 region0 addr configuration register"]
pub mod core_0_area_dram0_0_max;
#[doc = "core0 dram0 region1 addr configuration register\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](core_0_area_dram0_1_min::R), [`W`](core_0_area_dram0_1_min::W)."]
pub type CORE_0_AREA_DRAM0_1_MIN =
    crate::Reg<core_0_area_dram0_1_min::CORE_0_AREA_DRAM0_1_MIN_SPEC>;
#[doc = "core0 dram0 region1 addr configuration register"]
pub mod core_0_area_dram0_1_min;
#[doc = "core0 dram0 region1 addr configuration register\n\nRead-write, reset value `0`. Fields: [`R`](core_0_area_dram0_1_max::R), [`W`](core_0_area_dram0_1_max::W)."]
pub type CORE_0_AREA_DRAM0_1_MAX =
    crate::Reg<core_0_area_dram0_1_max::CORE_0_AREA_DRAM0_1_MAX_SPEC>;
#[doc = "core0 dram0 region1 addr configuration register"]
pub mod core_0_area_dram0_1_max;
#[doc = "core0 PIF region0 addr configuration register\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](core_0_area_pif_0_min::R), [`W`](core_0_area_pif_0_min::W)."]
pub type CORE_0_AREA_PIF_0_MIN = crate::Reg<core_0_area_pif_0_min::CORE_0_AREA_PIF_0_MIN_SPEC>;
#[doc = "core0 PIF region0 addr configuration register"]
pub mod core_0_area_pif_0_min;
#[doc = "core0 PIF region0 addr configuration register\n\nRead-write, reset value `0`. Fields: [`R`](core_0_area_pif_0_max::R), [`W`](core_0_area_pif_0_max::W)."]
pub type CORE_0_AREA_PIF_0_MAX = crate::Reg<core_0_area_pif_0_max::CORE_0_AREA_PIF_0_MAX_SPEC>;
#[doc = "core0 PIF region0 addr configuration register"]
pub mod core_0_area_pif_0_max;
#[doc = "core0 PIF region1 addr configuration register\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](core_0_area_pif_1_min::R), [`W`](core_0_area_pif_1_min::W)."]
pub type CORE_0_AREA_PIF_1_MIN = crate::Reg<core_0_area_pif_1_min::CORE_0_AREA_PIF_1_MIN_SPEC>;
#[doc = "core0 PIF region1 addr configuration register"]
pub mod core_0_area_pif_1_min;
#[doc = "core0 PIF region1 addr configuration register\n\nRead-write, reset value `0`. Fields: [`R`](core_0_area_pif_1_max::R), [`W`](core_0_area_pif_1_max::W)."]
pub type CORE_0_AREA_PIF_1_MAX = crate::Reg<core_0_area_pif_1_max::CORE_0_AREA_PIF_1_MAX_SPEC>;
#[doc = "core0 PIF region1 addr configuration register"]
pub mod core_0_area_pif_1_max;
#[doc = "core0 area pc status register\n\nRead-only, reset value `0`. Fields: [`R`](core_0_area_pc::R)."]
pub type CORE_0_AREA_PC = crate::Reg<core_0_area_pc::CORE_0_AREA_PC_SPEC>;
#[doc = "core0 area pc status register"]
pub mod core_0_area_pc;
#[doc = "core0 area sp status register\n\nRead-only, reset value `0`. Fields: [`R`](core_0_area_sp::R)."]
pub type CORE_0_AREA_SP = crate::Reg<core_0_area_sp::CORE_0_AREA_SP_SPEC>;
#[doc = "core0 area sp status register"]
pub mod core_0_area_sp;
#[doc = "stack min value\n\nRead-write, reset value `0`. Fields: [`R`](core_0_sp_min::R), [`W`](core_0_sp_min::W)."]
pub type CORE_0_SP_MIN = crate::Reg<core_0_sp_min::CORE_0_SP_MIN_SPEC>;
#[doc = "stack min value"]
pub mod core_0_sp_min;
#[doc = "stack max value\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](core_0_sp_max::R), [`W`](core_0_sp_max::W)."]
pub type CORE_0_SP_MAX = crate::Reg<core_0_sp_max::CORE_0_SP_MAX_SPEC>;
#[doc = "stack max value"]
pub mod core_0_sp_max;
#[doc = "stack monitor pc status register\n\nRead-only, reset value `0`. Fields: [`R`](core_0_sp_pc::R)."]
pub type CORE_0_SP_PC = crate::Reg<core_0_sp_pc::CORE_0_SP_PC_SPEC>;
#[doc = "stack monitor pc status register"]
pub mod core_0_sp_pc;
#[doc = "record enable configuration register\n\nRead-write, reset value `0`. Fields: [`R`](core_0_rcd_en::R), [`W`](core_0_rcd_en::W)."]
pub type CORE_0_RCD_EN = crate::Reg<core_0_rcd_en::CORE_0_RCD_EN_SPEC>;
#[doc = "record enable configuration register"]
pub mod core_0_rcd_en;
#[doc = "record status regsiter\n\nRead-only, reset value `0`. Fields: [`R`](core_0_rcd_pdebugpc::R)."]
pub type CORE_0_RCD_PDEBUGPC = crate::Reg<core_0_rcd_pdebugpc::CORE_0_RCD_PDEBUGPC_SPEC>;
#[doc = "record status regsiter"]
pub mod core_0_rcd_pdebugpc;
#[doc = "record status regsiter\n\nRead-only, reset value `0`. Fields: [`R`](core_0_rcd_pdebugsp::R)."]
pub type CORE_0_RCD_PDEBUGSP = crate::Reg<core_0_rcd_pdebugsp::CORE_0_RCD_PDEBUGSP_SPEC>;
#[doc = "record status regsiter"]
pub mod core_0_rcd_pdebugsp;
#[doc = "exception monitor status register0\n\nRead-only, reset value `0`. Fields: [`R`](core_0_iram0_exception_monitor_0::R)."]
pub type CORE_0_IRAM0_EXCEPTION_MONITOR_0 =
    crate::Reg<core_0_iram0_exception_monitor_0::CORE_0_IRAM0_EXCEPTION_MONITOR_0_SPEC>;
#[doc = "exception monitor status register0"]
pub mod core_0_iram0_exception_monitor_0;
#[doc = "exception monitor status register1\n\nRead-only, reset value `0`. Fields: [`R`](core_0_iram0_exception_monitor_1::R)."]
pub type CORE_0_IRAM0_EXCEPTION_MONITOR_1 =
    crate::Reg<core_0_iram0_exception_monitor_1::CORE_0_IRAM0_EXCEPTION_MONITOR_1_SPEC>;
#[doc = "exception monitor status register1"]
pub mod core_0_iram0_exception_monitor_1;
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
#[doc = "exception monitor status register5\n\nRead-only, reset value `0`. Fields: [`R`](core_0_dram0_exception_monitor_3::R)."]
pub type CORE_0_DRAM0_EXCEPTION_MONITOR_3 =
    crate::Reg<core_0_dram0_exception_monitor_3::CORE_0_DRAM0_EXCEPTION_MONITOR_3_SPEC>;
#[doc = "exception monitor status register5"]
pub mod core_0_dram0_exception_monitor_3;
#[doc = "exception monitor status register6\n\nRead-only, reset value `0`. Fields: [`R`](core_0_dram0_exception_monitor_4::R)."]
pub type CORE_0_DRAM0_EXCEPTION_MONITOR_4 =
    crate::Reg<core_0_dram0_exception_monitor_4::CORE_0_DRAM0_EXCEPTION_MONITOR_4_SPEC>;
#[doc = "exception monitor status register6"]
pub mod core_0_dram0_exception_monitor_4;
#[doc = "exception monitor status register7\n\nRead-only, reset value `0`. Fields: [`R`](core_0_dram0_exception_monitor_5::R)."]
pub type CORE_0_DRAM0_EXCEPTION_MONITOR_5 =
    crate::Reg<core_0_dram0_exception_monitor_5::CORE_0_DRAM0_EXCEPTION_MONITOR_5_SPEC>;
#[doc = "exception monitor status register7"]
pub mod core_0_dram0_exception_monitor_5;
#[doc = "cpu status register\n\nRead-only, reset value `0`. Fields: [`R`](core_0_lastpc_before_exception::R)."]
pub type CORE_0_LASTPC_BEFORE_EXCEPTION =
    crate::Reg<core_0_lastpc_before_exception::CORE_0_LASTPC_BEFORE_EXCEPTION_SPEC>;
#[doc = "cpu status register"]
pub mod core_0_lastpc_before_exception;
#[doc = "cpu status register\n\nRead-only, reset value `0`. Fields: [`R`](core_0_debug_mode::R)."]
pub type CORE_0_DEBUG_MODE = crate::Reg<core_0_debug_mode::CORE_0_DEBUG_MODE_SPEC>;
#[doc = "cpu status register"]
pub mod core_0_debug_mode;
#[doc = "core1 monitor enable configuration register\n\nRead-write, reset value `0`. Fields: [`R`](core_1_intr_ena::R), [`W`](core_1_intr_ena::W)."]
pub type CORE_1_INTR_ENA = crate::Reg<core_1_intr_ena::CORE_1_INTR_ENA_SPEC>;
#[doc = "core1 monitor enable configuration register"]
pub mod core_1_intr_ena;
#[doc = "core1 monitor interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](core_1_intr_raw::R)."]
pub type CORE_1_INTR_RAW = crate::Reg<core_1_intr_raw::CORE_1_INTR_RAW_SPEC>;
#[doc = "core1 monitor interrupt status register"]
pub mod core_1_intr_raw;
#[doc = "core1 monitor interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](core_1_intr_rls::R), [`W`](core_1_intr_rls::W)."]
pub type CORE_1_INTR_RLS = crate::Reg<core_1_intr_rls::CORE_1_INTR_RLS_SPEC>;
#[doc = "core1 monitor interrupt enable register"]
pub mod core_1_intr_rls;
#[doc = "core1 monitor interrupt clr register\n\nWrite-only, reset value `0`. Fields: [`W`](core_1_intr_clr::W)."]
pub type CORE_1_INTR_CLR = crate::Reg<core_1_intr_clr::CORE_1_INTR_CLR_SPEC>;
#[doc = "core1 monitor interrupt clr register"]
pub mod core_1_intr_clr;
#[doc = "core1 dram0 region0 addr configuration register\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](core_1_area_dram0_0_min::R), [`W`](core_1_area_dram0_0_min::W)."]
pub type CORE_1_AREA_DRAM0_0_MIN =
    crate::Reg<core_1_area_dram0_0_min::CORE_1_AREA_DRAM0_0_MIN_SPEC>;
#[doc = "core1 dram0 region0 addr configuration register"]
pub mod core_1_area_dram0_0_min;
#[doc = "core1 dram0 region0 addr configuration register\n\nRead-write, reset value `0`. Fields: [`R`](core_1_area_dram0_0_max::R), [`W`](core_1_area_dram0_0_max::W)."]
pub type CORE_1_AREA_DRAM0_0_MAX =
    crate::Reg<core_1_area_dram0_0_max::CORE_1_AREA_DRAM0_0_MAX_SPEC>;
#[doc = "core1 dram0 region0 addr configuration register"]
pub mod core_1_area_dram0_0_max;
#[doc = "core1 dram0 region1 addr configuration register\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](core_1_area_dram0_1_min::R), [`W`](core_1_area_dram0_1_min::W)."]
pub type CORE_1_AREA_DRAM0_1_MIN =
    crate::Reg<core_1_area_dram0_1_min::CORE_1_AREA_DRAM0_1_MIN_SPEC>;
#[doc = "core1 dram0 region1 addr configuration register"]
pub mod core_1_area_dram0_1_min;
#[doc = "core1 dram0 region1 addr configuration register\n\nRead-write, reset value `0`. Fields: [`R`](core_1_area_dram0_1_max::R), [`W`](core_1_area_dram0_1_max::W)."]
pub type CORE_1_AREA_DRAM0_1_MAX =
    crate::Reg<core_1_area_dram0_1_max::CORE_1_AREA_DRAM0_1_MAX_SPEC>;
#[doc = "core1 dram0 region1 addr configuration register"]
pub mod core_1_area_dram0_1_max;
#[doc = "core1 PIF region0 addr configuration register\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](core_1_area_pif_0_min::R), [`W`](core_1_area_pif_0_min::W)."]
pub type CORE_1_AREA_PIF_0_MIN = crate::Reg<core_1_area_pif_0_min::CORE_1_AREA_PIF_0_MIN_SPEC>;
#[doc = "core1 PIF region0 addr configuration register"]
pub mod core_1_area_pif_0_min;
#[doc = "core1 PIF region0 addr configuration register\n\nRead-write, reset value `0`. Fields: [`R`](core_1_area_pif_0_max::R), [`W`](core_1_area_pif_0_max::W)."]
pub type CORE_1_AREA_PIF_0_MAX = crate::Reg<core_1_area_pif_0_max::CORE_1_AREA_PIF_0_MAX_SPEC>;
#[doc = "core1 PIF region0 addr configuration register"]
pub mod core_1_area_pif_0_max;
#[doc = "core1 PIF region1 addr configuration register\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](core_1_area_pif_1_min::R), [`W`](core_1_area_pif_1_min::W)."]
pub type CORE_1_AREA_PIF_1_MIN = crate::Reg<core_1_area_pif_1_min::CORE_1_AREA_PIF_1_MIN_SPEC>;
#[doc = "core1 PIF region1 addr configuration register"]
pub mod core_1_area_pif_1_min;
#[doc = "core1 PIF region1 addr configuration register\n\nRead-write, reset value `0`. Fields: [`R`](core_1_area_pif_1_max::R), [`W`](core_1_area_pif_1_max::W)."]
pub type CORE_1_AREA_PIF_1_MAX = crate::Reg<core_1_area_pif_1_max::CORE_1_AREA_PIF_1_MAX_SPEC>;
#[doc = "core1 PIF region1 addr configuration register"]
pub mod core_1_area_pif_1_max;
#[doc = "core1 area pc status register\n\nRead-only, reset value `0`. Fields: [`R`](core_1_area_pc::R)."]
pub type CORE_1_AREA_PC = crate::Reg<core_1_area_pc::CORE_1_AREA_PC_SPEC>;
#[doc = "core1 area pc status register"]
pub mod core_1_area_pc;
#[doc = "core1 area sp status register\n\nRead-only, reset value `0`. Fields: [`R`](core_1_area_sp::R)."]
pub type CORE_1_AREA_SP = crate::Reg<core_1_area_sp::CORE_1_AREA_SP_SPEC>;
#[doc = "core1 area sp status register"]
pub mod core_1_area_sp;
#[doc = "stack min value\n\nRead-write, reset value `0`. Fields: [`R`](core_1_sp_min::R), [`W`](core_1_sp_min::W)."]
pub type CORE_1_SP_MIN = crate::Reg<core_1_sp_min::CORE_1_SP_MIN_SPEC>;
#[doc = "stack min value"]
pub mod core_1_sp_min;
#[doc = "stack max value\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](core_1_sp_max::R), [`W`](core_1_sp_max::W)."]
pub type CORE_1_SP_MAX = crate::Reg<core_1_sp_max::CORE_1_SP_MAX_SPEC>;
#[doc = "stack max value"]
pub mod core_1_sp_max;
#[doc = "stack monitor pc status register\n\nRead-only, reset value `0`. Fields: [`R`](core_1_sp_pc::R)."]
pub type CORE_1_SP_PC = crate::Reg<core_1_sp_pc::CORE_1_SP_PC_SPEC>;
#[doc = "stack monitor pc status register"]
pub mod core_1_sp_pc;
#[doc = "record enable configuration register\n\nRead-write, reset value `0`. Fields: [`R`](core_1_rcd_en::R), [`W`](core_1_rcd_en::W)."]
pub type CORE_1_RCD_EN = crate::Reg<core_1_rcd_en::CORE_1_RCD_EN_SPEC>;
#[doc = "record enable configuration register"]
pub mod core_1_rcd_en;
#[doc = "record status regsiter\n\nRead-only, reset value `0`. Fields: [`R`](core_1_rcd_pdebugpc::R)."]
pub type CORE_1_RCD_PDEBUGPC = crate::Reg<core_1_rcd_pdebugpc::CORE_1_RCD_PDEBUGPC_SPEC>;
#[doc = "record status regsiter"]
pub mod core_1_rcd_pdebugpc;
#[doc = "record status regsiter\n\nRead-only, reset value `0`. Fields: [`R`](core_1_rcd_pdebugsp::R)."]
pub type CORE_1_RCD_PDEBUGSP = crate::Reg<core_1_rcd_pdebugsp::CORE_1_RCD_PDEBUGSP_SPEC>;
#[doc = "record status regsiter"]
pub mod core_1_rcd_pdebugsp;
#[doc = "exception monitor status register0\n\nRead-only, reset value `0`. Fields: [`R`](core_1_iram0_exception_monitor_0::R)."]
pub type CORE_1_IRAM0_EXCEPTION_MONITOR_0 =
    crate::Reg<core_1_iram0_exception_monitor_0::CORE_1_IRAM0_EXCEPTION_MONITOR_0_SPEC>;
#[doc = "exception monitor status register0"]
pub mod core_1_iram0_exception_monitor_0;
#[doc = "exception monitor status register1\n\nRead-only, reset value `0`. Fields: [`R`](core_1_iram0_exception_monitor_1::R)."]
pub type CORE_1_IRAM0_EXCEPTION_MONITOR_1 =
    crate::Reg<core_1_iram0_exception_monitor_1::CORE_1_IRAM0_EXCEPTION_MONITOR_1_SPEC>;
#[doc = "exception monitor status register1"]
pub mod core_1_iram0_exception_monitor_1;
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
#[doc = "exception monitor status register5\n\nRead-only, reset value `0`. Fields: [`R`](core_1_dram0_exception_monitor_3::R)."]
pub type CORE_1_DRAM0_EXCEPTION_MONITOR_3 =
    crate::Reg<core_1_dram0_exception_monitor_3::CORE_1_DRAM0_EXCEPTION_MONITOR_3_SPEC>;
#[doc = "exception monitor status register5"]
pub mod core_1_dram0_exception_monitor_3;
#[doc = "exception monitor status register6\n\nRead-only, reset value `0`. Fields: [`R`](core_1_dram0_exception_monitor_4::R)."]
pub type CORE_1_DRAM0_EXCEPTION_MONITOR_4 =
    crate::Reg<core_1_dram0_exception_monitor_4::CORE_1_DRAM0_EXCEPTION_MONITOR_4_SPEC>;
#[doc = "exception monitor status register6"]
pub mod core_1_dram0_exception_monitor_4;
#[doc = "exception monitor status register7\n\nRead-only, reset value `0`. Fields: [`R`](core_1_dram0_exception_monitor_5::R)."]
pub type CORE_1_DRAM0_EXCEPTION_MONITOR_5 =
    crate::Reg<core_1_dram0_exception_monitor_5::CORE_1_DRAM0_EXCEPTION_MONITOR_5_SPEC>;
#[doc = "exception monitor status register7"]
pub mod core_1_dram0_exception_monitor_5;
#[doc = "cpu status register\n\nRead-only, reset value `0`. Fields: [`R`](core_1_lastpc_before_exception::R)."]
pub type CORE_1_LASTPC_BEFORE_EXCEPTION =
    crate::Reg<core_1_lastpc_before_exception::CORE_1_LASTPC_BEFORE_EXCEPTION_SPEC>;
#[doc = "cpu status register"]
pub mod core_1_lastpc_before_exception;
#[doc = "cpu status register\n\nRead-only, reset value `0`. Fields: [`R`](core_1_debug_mode::R)."]
pub type CORE_1_DEBUG_MODE = crate::Reg<core_1_debug_mode::CORE_1_DEBUG_MODE_SPEC>;
#[doc = "cpu status register"]
pub mod core_1_debug_mode;
#[doc = "exception monitor status register6\n\nRead-write, reset value `0`. Fields: [`R`](core_x_iram0_dram0_exception_monitor_0::R), [`W`](core_x_iram0_dram0_exception_monitor_0::W)."]
pub type CORE_X_IRAM0_DRAM0_EXCEPTION_MONITOR_0 =
    crate::Reg<core_x_iram0_dram0_exception_monitor_0::CORE_X_IRAM0_DRAM0_EXCEPTION_MONITOR_0_SPEC>;
#[doc = "exception monitor status register6"]
pub mod core_x_iram0_dram0_exception_monitor_0;
#[doc = "exception monitor status register7\n\nRead-write, reset value `0`. Fields: [`R`](core_x_iram0_dram0_exception_monitor_1::R), [`W`](core_x_iram0_dram0_exception_monitor_1::W)."]
pub type CORE_X_IRAM0_DRAM0_EXCEPTION_MONITOR_1 =
    crate::Reg<core_x_iram0_dram0_exception_monitor_1::CORE_X_IRAM0_DRAM0_EXCEPTION_MONITOR_1_SPEC>;
#[doc = "exception monitor status register7"]
pub mod core_x_iram0_dram0_exception_monitor_1;
#[doc = "clock register\n\nRead-write, reset value `0x01`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "clock register"]
pub mod clock_gate;
#[doc = "version register\n\nRead-write, reset value `0x0210_9130`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "version register"]
pub mod date;
