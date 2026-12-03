#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Cluster CPU%s, containing CORE_?_MONTR_ENA, CORE_?_INTR_RAW, CORE_?_INTR_ENA, CORE_?_INTR_CLR, CORE_?_AREA_DRAM0_0_MIN, CORE_?_AREA_DRAM0_0_MAX, CORE_?_AREA_DRAM0_1_MIN, CORE_?_AREA_DRAM0_1_MAX, CORE_?_AREA_PIF_0_MIN, CORE_?_AREA_PIF_0_MAX, CORE_?_AREA_PIF_1_MIN, CORE_?_AREA_PIF_1_MAX, CORE_?_AREA_PC, CORE_?_AREA_SP, CORE_?_SP_MIN, CORE_?_SP_MAX, CORE_?_SP_PC, CORE_?_RCD_EN, CORE_?_RCD_PDEBUGPC, CORE_?_RCD_PDEBUGSP, CORE_?_IRAM0_EXCEPTION_MONITOR_0, CORE_?_DRAM0_EXCEPTION_MONITOR_0, CORE_?_DRAM0_EXCEPTION_MONITOR_1, CORE_?_DRAM0_EXCEPTION_MONITOR_2, CORE_?_LASTPC_BEFORE_EXCEPTION, CORE_?_DEBUG_MODE, CORE_?_TRACE_LOCKUP_CAUSE_0, CORE_?_TRACE_LOCKUP_TVAL_0, CORE_?_TRACE_LOCKUP_IADDR_0, CORE_?_TRACE_LOCKUP_PRIV_0, CORE_?_TRACE_LOCKUP_CAUSE_1, CORE_?_TRACE_LOCKUP_TVAL_1, CORE_?_TRACE_LOCKUP_IADDR_1, CORE_?_TRACE_LOCKUP_PRIV_1"]
pub struct CPU {
    ptr: *mut u8,
}
unsafe impl Send for CPU {}
unsafe impl crate::FromPtr for CPU {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl CPU {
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
    pub const fn montr_ena(self) -> MONTR_ENA {
        unsafe { <MONTR_ENA>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - core0 monitor interrupt status register"]
    #[inline(always)]
    pub const fn intr_raw(self) -> INTR_RAW {
        unsafe { <INTR_RAW>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - core0 monitor interrupt enable register"]
    #[inline(always)]
    pub const fn intr_ena(self) -> INTR_ENA {
        unsafe { <INTR_ENA>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - core0 monitor interrupt clear register"]
    #[inline(always)]
    pub const fn intr_clr(self) -> INTR_CLR {
        unsafe { <INTR_CLR>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Configures lower boundary address of region 0 monitored on Data bus"]
    #[inline(always)]
    pub const fn area_dram0_0_min(self) -> AREA_DRAM0_0_MIN {
        unsafe { <AREA_DRAM0_0_MIN>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - Configures upper boundary address of region 0 monitored on Data bus"]
    #[inline(always)]
    pub const fn area_dram0_0_max(self) -> AREA_DRAM0_0_MAX {
        unsafe { <AREA_DRAM0_0_MAX>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - Configures lower boundary address of region 1 monitored on Data bus"]
    #[inline(always)]
    pub const fn area_dram0_1_min(self) -> AREA_DRAM0_1_MIN {
        unsafe { <AREA_DRAM0_1_MIN>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - Configures upper boundary address of region 1 monitored on Data bus"]
    #[inline(always)]
    pub const fn area_dram0_1_max(self) -> AREA_DRAM0_1_MAX {
        unsafe { <AREA_DRAM0_1_MAX>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Configures lower boundary address of region 0 monitored on Peripheral bus"]
    #[inline(always)]
    pub const fn area_pif_0_min(self) -> AREA_PIF_0_MIN {
        unsafe { <AREA_PIF_0_MIN>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - Configures upper boundary address of region 0 monitored on Peripheral bus"]
    #[inline(always)]
    pub const fn area_pif_0_max(self) -> AREA_PIF_0_MAX {
        unsafe { <AREA_PIF_0_MAX>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Configures lower boundary address of region 1 monitored on Peripheral bus"]
    #[inline(always)]
    pub const fn area_pif_1_min(self) -> AREA_PIF_1_MIN {
        unsafe { <AREA_PIF_1_MIN>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - Configures upper boundary address of region 1 monitored on Peripheral bus"]
    #[inline(always)]
    pub const fn area_pif_1_max(self) -> AREA_PIF_1_MAX {
        unsafe { <AREA_PIF_1_MAX>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - Region monitoring HP CPU PC status register"]
    #[inline(always)]
    pub const fn area_pc(self) -> AREA_PC {
        unsafe { <AREA_PC>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - Region monitoring HP CPU SP status register"]
    #[inline(always)]
    pub const fn area_sp(self) -> AREA_SP {
        unsafe { <AREA_SP>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - Configures stack monitoring lower boundary address"]
    #[inline(always)]
    pub const fn sp_min(self) -> SP_MIN {
        unsafe { <SP_MIN>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - Configures stack monitoring upper boundary address"]
    #[inline(always)]
    pub const fn sp_max(self) -> SP_MAX {
        unsafe { <SP_MAX>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - Stack monitoring HP CPU PC status register"]
    #[inline(always)]
    pub const fn sp_pc(self) -> SP_PC {
        unsafe { <SP_PC>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - HP CPU PC logging enable register"]
    #[inline(always)]
    pub const fn rcd_en(self) -> RCD_EN {
        unsafe { <RCD_EN>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - PC logging register"]
    #[inline(always)]
    pub const fn rcd_pdebugpc(self) -> RCD_PDEBUGPC {
        unsafe { <RCD_PDEBUGPC>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - PC logging register"]
    #[inline(always)]
    pub const fn rcd_pdebugsp(self) -> RCD_PDEBUGSP {
        unsafe { <RCD_PDEBUGSP>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - exception monitor status register0"]
    #[inline(always)]
    pub const fn iram0_exception_monitor_0(self) -> IRAM0_EXCEPTION_MONITOR_0 {
        unsafe { <IRAM0_EXCEPTION_MONITOR_0>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - exception monitor status register2"]
    #[inline(always)]
    pub const fn dram0_exception_monitor_0(self) -> DRAM0_EXCEPTION_MONITOR_0 {
        unsafe { <DRAM0_EXCEPTION_MONITOR_0>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - exception monitor status register3"]
    #[inline(always)]
    pub const fn dram0_exception_monitor_1(self) -> DRAM0_EXCEPTION_MONITOR_1 {
        unsafe { <DRAM0_EXCEPTION_MONITOR_1>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - exception monitor status register4"]
    #[inline(always)]
    pub const fn dram0_exception_monitor_2(self) -> DRAM0_EXCEPTION_MONITOR_2 {
        unsafe { <DRAM0_EXCEPTION_MONITOR_2>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - cpu status register"]
    #[inline(always)]
    pub const fn lastpc_before_exception(self) -> LASTPC_BEFORE_EXCEPTION {
        unsafe { <LASTPC_BEFORE_EXCEPTION>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - cpu status register"]
    #[inline(always)]
    pub const fn debug_mode(self) -> DEBUG_MODE {
        unsafe { <DEBUG_MODE>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - TRACE lockup cause logging register"]
    #[inline(always)]
    pub const fn trace_lockup_cause_0(self) -> TRACE_LOCKUP_CAUSE_0 {
        unsafe { <TRACE_LOCKUP_CAUSE_0>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - TRACE lockup tval logging register"]
    #[inline(always)]
    pub const fn trace_lockup_tval_0(self) -> TRACE_LOCKUP_TVAL_0 {
        unsafe { <TRACE_LOCKUP_TVAL_0>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - TRACE lockup iaddr logging register"]
    #[inline(always)]
    pub const fn trace_lockup_iaddr_0(self) -> TRACE_LOCKUP_IADDR_0 {
        unsafe { <TRACE_LOCKUP_IADDR_0>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - TRACE lockup priv logging register"]
    #[inline(always)]
    pub const fn trace_lockup_priv_0(self) -> TRACE_LOCKUP_PRIV_0 {
        unsafe { <TRACE_LOCKUP_PRIV_0>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - TRACE lockup cause logging register"]
    #[inline(always)]
    pub const fn trace_lockup_cause_1(self) -> TRACE_LOCKUP_CAUSE_1 {
        unsafe { <TRACE_LOCKUP_CAUSE_1>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - TRACE lockup tval logging register"]
    #[inline(always)]
    pub const fn trace_lockup_tval_1(self) -> TRACE_LOCKUP_TVAL_1 {
        unsafe { <TRACE_LOCKUP_TVAL_1>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - TRACE lockup iaddr logging register"]
    #[inline(always)]
    pub const fn trace_lockup_iaddr_1(self) -> TRACE_LOCKUP_IADDR_1 {
        unsafe { <TRACE_LOCKUP_IADDR_1>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - TRACE lockup priv logging register"]
    #[inline(always)]
    pub const fn trace_lockup_priv_1(self) -> TRACE_LOCKUP_PRIV_1 {
        unsafe { <TRACE_LOCKUP_PRIV_1>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
}
#[doc = "core0 monitor enable configuration register\n\nRead-write, reset value `0`. Fields: [`R`](montr_ena::R), [`W`](montr_ena::W)."]
pub type MONTR_ENA = crate::Reg<montr_ena::MONTR_ENA_SPEC>;
#[doc = "core0 monitor enable configuration register"]
pub mod montr_ena;
#[doc = "core0 monitor interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](intr_raw::R)."]
pub type INTR_RAW = crate::Reg<intr_raw::INTR_RAW_SPEC>;
#[doc = "core0 monitor interrupt status register"]
pub mod intr_raw;
#[doc = "core0 monitor interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](intr_ena::R), [`W`](intr_ena::W)."]
pub type INTR_ENA = crate::Reg<intr_ena::INTR_ENA_SPEC>;
#[doc = "core0 monitor interrupt enable register"]
pub mod intr_ena;
#[doc = "core0 monitor interrupt clear register\n\nWrite-only, reset value `0`. Fields: [`W`](intr_clr::W)."]
pub type INTR_CLR = crate::Reg<intr_clr::INTR_CLR_SPEC>;
#[doc = "core0 monitor interrupt clear register"]
pub mod intr_clr;
#[doc = "Configures lower boundary address of region 0 monitored on Data bus\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](area_dram0_0_min::R), [`W`](area_dram0_0_min::W)."]
pub type AREA_DRAM0_0_MIN = crate::Reg<area_dram0_0_min::AREA_DRAM0_0_MIN_SPEC>;
#[doc = "Configures lower boundary address of region 0 monitored on Data bus"]
pub mod area_dram0_0_min;
#[doc = "Configures upper boundary address of region 0 monitored on Data bus\n\nRead-write, reset value `0`. Fields: [`R`](area_dram0_0_max::R), [`W`](area_dram0_0_max::W)."]
pub type AREA_DRAM0_0_MAX = crate::Reg<area_dram0_0_max::AREA_DRAM0_0_MAX_SPEC>;
#[doc = "Configures upper boundary address of region 0 monitored on Data bus"]
pub mod area_dram0_0_max;
#[doc = "Configures lower boundary address of region 1 monitored on Data bus\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](area_dram0_1_min::R), [`W`](area_dram0_1_min::W)."]
pub type AREA_DRAM0_1_MIN = crate::Reg<area_dram0_1_min::AREA_DRAM0_1_MIN_SPEC>;
#[doc = "Configures lower boundary address of region 1 monitored on Data bus"]
pub mod area_dram0_1_min;
#[doc = "Configures upper boundary address of region 1 monitored on Data bus\n\nRead-write, reset value `0`. Fields: [`R`](area_dram0_1_max::R), [`W`](area_dram0_1_max::W)."]
pub type AREA_DRAM0_1_MAX = crate::Reg<area_dram0_1_max::AREA_DRAM0_1_MAX_SPEC>;
#[doc = "Configures upper boundary address of region 1 monitored on Data bus"]
pub mod area_dram0_1_max;
#[doc = "Configures lower boundary address of region 0 monitored on Peripheral bus\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](area_pif_0_min::R), [`W`](area_pif_0_min::W)."]
pub type AREA_PIF_0_MIN = crate::Reg<area_pif_0_min::AREA_PIF_0_MIN_SPEC>;
#[doc = "Configures lower boundary address of region 0 monitored on Peripheral bus"]
pub mod area_pif_0_min;
#[doc = "Configures upper boundary address of region 0 monitored on Peripheral bus\n\nRead-write, reset value `0`. Fields: [`R`](area_pif_0_max::R), [`W`](area_pif_0_max::W)."]
pub type AREA_PIF_0_MAX = crate::Reg<area_pif_0_max::AREA_PIF_0_MAX_SPEC>;
#[doc = "Configures upper boundary address of region 0 monitored on Peripheral bus"]
pub mod area_pif_0_max;
#[doc = "Configures lower boundary address of region 1 monitored on Peripheral bus\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](area_pif_1_min::R), [`W`](area_pif_1_min::W)."]
pub type AREA_PIF_1_MIN = crate::Reg<area_pif_1_min::AREA_PIF_1_MIN_SPEC>;
#[doc = "Configures lower boundary address of region 1 monitored on Peripheral bus"]
pub mod area_pif_1_min;
#[doc = "Configures upper boundary address of region 1 monitored on Peripheral bus\n\nRead-write, reset value `0`. Fields: [`R`](area_pif_1_max::R), [`W`](area_pif_1_max::W)."]
pub type AREA_PIF_1_MAX = crate::Reg<area_pif_1_max::AREA_PIF_1_MAX_SPEC>;
#[doc = "Configures upper boundary address of region 1 monitored on Peripheral bus"]
pub mod area_pif_1_max;
#[doc = "Region monitoring HP CPU PC status register\n\nRead-only, reset value `0`. Fields: [`R`](area_pc::R)."]
pub type AREA_PC = crate::Reg<area_pc::AREA_PC_SPEC>;
#[doc = "Region monitoring HP CPU PC status register"]
pub mod area_pc;
#[doc = "Region monitoring HP CPU SP status register\n\nRead-only, reset value `0`. Fields: [`R`](area_sp::R)."]
pub type AREA_SP = crate::Reg<area_sp::AREA_SP_SPEC>;
#[doc = "Region monitoring HP CPU SP status register"]
pub mod area_sp;
#[doc = "Configures stack monitoring lower boundary address\n\nRead-write, reset value `0`. Fields: [`R`](sp_min::R), [`W`](sp_min::W)."]
pub type SP_MIN = crate::Reg<sp_min::SP_MIN_SPEC>;
#[doc = "Configures stack monitoring lower boundary address"]
pub mod sp_min;
#[doc = "Configures stack monitoring upper boundary address\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](sp_max::R), [`W`](sp_max::W)."]
pub type SP_MAX = crate::Reg<sp_max::SP_MAX_SPEC>;
#[doc = "Configures stack monitoring upper boundary address"]
pub mod sp_max;
#[doc = "Stack monitoring HP CPU PC status register\n\nRead-only, reset value `0`. Fields: [`R`](sp_pc::R)."]
pub type SP_PC = crate::Reg<sp_pc::SP_PC_SPEC>;
#[doc = "Stack monitoring HP CPU PC status register"]
pub mod sp_pc;
#[doc = "HP CPU PC logging enable register\n\nRead-write, reset value `0`. Fields: [`R`](rcd_en::R), [`W`](rcd_en::W)."]
pub type RCD_EN = crate::Reg<rcd_en::RCD_EN_SPEC>;
#[doc = "HP CPU PC logging enable register"]
pub mod rcd_en;
#[doc = "PC logging register\n\nRead-only, reset value `0`. Fields: [`R`](rcd_pdebugpc::R)."]
pub type RCD_PDEBUGPC = crate::Reg<rcd_pdebugpc::RCD_PDEBUGPC_SPEC>;
#[doc = "PC logging register"]
pub mod rcd_pdebugpc;
#[doc = "PC logging register\n\nRead-only, reset value `0`. Fields: [`R`](rcd_pdebugsp::R)."]
pub type RCD_PDEBUGSP = crate::Reg<rcd_pdebugsp::RCD_PDEBUGSP_SPEC>;
#[doc = "PC logging register"]
pub mod rcd_pdebugsp;
#[doc = "exception monitor status register0\n\nRead-only, reset value `0`. Fields: [`R`](iram0_exception_monitor_0::R)."]
pub type IRAM0_EXCEPTION_MONITOR_0 =
    crate::Reg<iram0_exception_monitor_0::IRAM0_EXCEPTION_MONITOR_0_SPEC>;
#[doc = "exception monitor status register0"]
pub mod iram0_exception_monitor_0;
#[doc = "exception monitor status register2\n\nRead-only, reset value `0`. Fields: [`R`](dram0_exception_monitor_0::R)."]
pub type DRAM0_EXCEPTION_MONITOR_0 =
    crate::Reg<dram0_exception_monitor_0::DRAM0_EXCEPTION_MONITOR_0_SPEC>;
#[doc = "exception monitor status register2"]
pub mod dram0_exception_monitor_0;
#[doc = "exception monitor status register3\n\nRead-only, reset value `0`. Fields: [`R`](dram0_exception_monitor_1::R)."]
pub type DRAM0_EXCEPTION_MONITOR_1 =
    crate::Reg<dram0_exception_monitor_1::DRAM0_EXCEPTION_MONITOR_1_SPEC>;
#[doc = "exception monitor status register3"]
pub mod dram0_exception_monitor_1;
#[doc = "exception monitor status register4\n\nRead-only, reset value `0`. Fields: [`R`](dram0_exception_monitor_2::R)."]
pub type DRAM0_EXCEPTION_MONITOR_2 =
    crate::Reg<dram0_exception_monitor_2::DRAM0_EXCEPTION_MONITOR_2_SPEC>;
#[doc = "exception monitor status register4"]
pub mod dram0_exception_monitor_2;
#[doc = "cpu status register\n\nRead-only, reset value `0`. Fields: [`R`](lastpc_before_exception::R)."]
pub type LASTPC_BEFORE_EXCEPTION =
    crate::Reg<lastpc_before_exception::LASTPC_BEFORE_EXCEPTION_SPEC>;
#[doc = "cpu status register"]
pub mod lastpc_before_exception;
#[doc = "cpu status register\n\nRead-only, reset value `0`. Fields: [`R`](debug_mode::R)."]
pub type DEBUG_MODE = crate::Reg<debug_mode::DEBUG_MODE_SPEC>;
#[doc = "cpu status register"]
pub mod debug_mode;
#[doc = "TRACE lockup cause logging register\n\nRead-only, reset value `0`. Fields: [`R`](trace_lockup_cause_0::R)."]
pub type TRACE_LOCKUP_CAUSE_0 = crate::Reg<trace_lockup_cause_0::TRACE_LOCKUP_CAUSE_0_SPEC>;
#[doc = "TRACE lockup cause logging register"]
pub mod trace_lockup_cause_0;
#[doc = "TRACE lockup tval logging register\n\nRead-only, reset value `0`. Fields: [`R`](trace_lockup_tval_0::R)."]
pub type TRACE_LOCKUP_TVAL_0 = crate::Reg<trace_lockup_tval_0::TRACE_LOCKUP_TVAL_0_SPEC>;
#[doc = "TRACE lockup tval logging register"]
pub mod trace_lockup_tval_0;
#[doc = "TRACE lockup iaddr logging register\n\nRead-only, reset value `0`. Fields: [`R`](trace_lockup_iaddr_0::R)."]
pub type TRACE_LOCKUP_IADDR_0 = crate::Reg<trace_lockup_iaddr_0::TRACE_LOCKUP_IADDR_0_SPEC>;
#[doc = "TRACE lockup iaddr logging register"]
pub mod trace_lockup_iaddr_0;
#[doc = "TRACE lockup priv logging register\n\nRead-only, reset value `0`. Fields: [`R`](trace_lockup_priv_0::R)."]
pub type TRACE_LOCKUP_PRIV_0 = crate::Reg<trace_lockup_priv_0::TRACE_LOCKUP_PRIV_0_SPEC>;
#[doc = "TRACE lockup priv logging register"]
pub mod trace_lockup_priv_0;
#[doc = "TRACE lockup cause logging register\n\nRead-only, reset value `0`. Fields: [`R`](trace_lockup_cause_1::R)."]
pub type TRACE_LOCKUP_CAUSE_1 = crate::Reg<trace_lockup_cause_1::TRACE_LOCKUP_CAUSE_1_SPEC>;
#[doc = "TRACE lockup cause logging register"]
pub mod trace_lockup_cause_1;
#[doc = "TRACE lockup tval logging register\n\nRead-only, reset value `0`. Fields: [`R`](trace_lockup_tval_1::R)."]
pub type TRACE_LOCKUP_TVAL_1 = crate::Reg<trace_lockup_tval_1::TRACE_LOCKUP_TVAL_1_SPEC>;
#[doc = "TRACE lockup tval logging register"]
pub mod trace_lockup_tval_1;
#[doc = "TRACE lockup iaddr logging register\n\nRead-only, reset value `0`. Fields: [`R`](trace_lockup_iaddr_1::R)."]
pub type TRACE_LOCKUP_IADDR_1 = crate::Reg<trace_lockup_iaddr_1::TRACE_LOCKUP_IADDR_1_SPEC>;
#[doc = "TRACE lockup iaddr logging register"]
pub mod trace_lockup_iaddr_1;
#[doc = "TRACE lockup priv logging register\n\nRead-only, reset value `0`. Fields: [`R`](trace_lockup_priv_1::R)."]
pub type TRACE_LOCKUP_PRIV_1 = crate::Reg<trace_lockup_priv_1::TRACE_LOCKUP_PRIV_1_SPEC>;
#[doc = "TRACE lockup priv logging register"]
pub mod trace_lockup_priv_1;
