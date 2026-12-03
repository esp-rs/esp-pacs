#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Cluster CPU%s, containing CORE_?_DEBUG_MODE, CORE_?_AREA_DRAM0_0_MAX, CORE_?_AREA_DRAM0_0_MIN, CORE_?_AREA_DRAM0_1_MAX, CORE_?_AREA_DRAM0_1_MIN, CORE_?_AREA_PC, CORE_?_AREA_PIF_0_MAX, CORE_?_AREA_PIF_0_MIN, CORE_?_AREA_PIF_1_MAX, CORE_?_AREA_PIF_1_MIN, CORE_?_AREA_SP, CORE_?_DRAM0_EXCEPTION_MONITOR_0, CORE_?_DRAM0_EXCEPTION_MONITOR_1, CORE_?_DRAM0_EXCEPTION_MONITOR_2, CORE_?_DRAM0_EXCEPTION_MONITOR_3, CORE_?_INTR_CLR, CORE_?_INTR_ENA, CORE_?_INTR_RAW, CORE_?_IRAM0_EXCEPTION_MONITOR_0, CORE_?_IRAM0_EXCEPTION_MONITOR_1, CORE_?_LASTPC_BEFORE_EXCEPTION, CORE_?_MONTR_ENA, CORE_?_RCD_EN, CORE_?_RCD_PDEBUGPC, CORE_?_RCD_PDEBUGSP, CORE_?_SP_MAX, CORE_?_SP_MIN, CORE_?_SP_PC"]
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
    #[doc = "0x00 - ASSIST_DEBUG_CORE_0_MONTR_ENA_REG"]
    #[inline(always)]
    pub const fn montr_ena(self) -> MONTR_ENA {
        unsafe { <MONTR_ENA>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - ASSIST_DEBUG_CORE_0_INTR_RAW_REG"]
    #[inline(always)]
    pub const fn intr_raw(self) -> INTR_RAW {
        unsafe { <INTR_RAW>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - ASSIST_DEBUG_CORE_0_INTR_ENA_REG"]
    #[inline(always)]
    pub const fn intr_ena(self) -> INTR_ENA {
        unsafe { <INTR_ENA>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - ASSIST_DEBUG_CORE_0_INTR_CLR_REG"]
    #[inline(always)]
    pub const fn intr_clr(self) -> INTR_CLR {
        unsafe { <INTR_CLR>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - ASSIST_DEBUG_CORE_0_AREA_DRAM0_0_MIN_REG"]
    #[inline(always)]
    pub const fn area_dram0_0_min(self) -> AREA_DRAM0_0_MIN {
        unsafe { <AREA_DRAM0_0_MIN>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - ASSIST_DEBUG_CORE_0_AREA_DRAM0_0_MAX_REG"]
    #[inline(always)]
    pub const fn area_dram0_0_max(self) -> AREA_DRAM0_0_MAX {
        unsafe { <AREA_DRAM0_0_MAX>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - ASSIST_DEBUG_CORE_0_AREA_DRAM0_1_MIN_REG"]
    #[inline(always)]
    pub const fn area_dram0_1_min(self) -> AREA_DRAM0_1_MIN {
        unsafe { <AREA_DRAM0_1_MIN>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - ASSIST_DEBUG_CORE_0_AREA_DRAM0_1_MAX_REG"]
    #[inline(always)]
    pub const fn area_dram0_1_max(self) -> AREA_DRAM0_1_MAX {
        unsafe { <AREA_DRAM0_1_MAX>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - ASSIST_DEBUG_CORE_0_AREA_PIF_0_MIN_REG"]
    #[inline(always)]
    pub const fn area_pif_0_min(self) -> AREA_PIF_0_MIN {
        unsafe { <AREA_PIF_0_MIN>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - ASSIST_DEBUG_CORE_0_AREA_PIF_0_MAX_REG"]
    #[inline(always)]
    pub const fn area_pif_0_max(self) -> AREA_PIF_0_MAX {
        unsafe { <AREA_PIF_0_MAX>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - ASSIST_DEBUG_CORE_0_AREA_PIF_1_MIN_REG"]
    #[inline(always)]
    pub const fn area_pif_1_min(self) -> AREA_PIF_1_MIN {
        unsafe { <AREA_PIF_1_MIN>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - ASSIST_DEBUG_CORE_0_AREA_PIF_1_MAX_REG"]
    #[inline(always)]
    pub const fn area_pif_1_max(self) -> AREA_PIF_1_MAX {
        unsafe { <AREA_PIF_1_MAX>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - ASSIST_DEBUG_CORE_0_AREA_PC_REG"]
    #[inline(always)]
    pub const fn area_pc(self) -> AREA_PC {
        unsafe { <AREA_PC>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - ASSIST_DEBUG_CORE_0_AREA_SP_REG"]
    #[inline(always)]
    pub const fn area_sp(self) -> AREA_SP {
        unsafe { <AREA_SP>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - ASSIST_DEBUG_CORE_0_SP_MIN_REG"]
    #[inline(always)]
    pub const fn sp_min(self) -> SP_MIN {
        unsafe { <SP_MIN>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - ASSIST_DEBUG_CORE_0_SP_MAX_REG"]
    #[inline(always)]
    pub const fn sp_max(self) -> SP_MAX {
        unsafe { <SP_MAX>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - ASSIST_DEBUG_CORE_0_SP_PC_REG"]
    #[inline(always)]
    pub const fn sp_pc(self) -> SP_PC {
        unsafe { <SP_PC>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - ASSIST_DEBUG_CORE_0_RCD_EN_REG"]
    #[inline(always)]
    pub const fn rcd_en(self) -> RCD_EN {
        unsafe { <RCD_EN>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - ASSIST_DEBUG_CORE_0_RCD_PDEBUGPC_REG"]
    #[inline(always)]
    pub const fn rcd_pdebugpc(self) -> RCD_PDEBUGPC {
        unsafe { <RCD_PDEBUGPC>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - ASSIST_DEBUG_CORE_0_RCD_PDEBUGSP_REG"]
    #[inline(always)]
    pub const fn rcd_pdebugsp(self) -> RCD_PDEBUGSP {
        unsafe { <RCD_PDEBUGSP>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - ASSIST_DEBUG_CORE_0_RCD_PDEBUGSP_REG"]
    #[inline(always)]
    pub const fn iram0_exception_monitor_0(self) -> IRAM0_EXCEPTION_MONITOR_0 {
        unsafe { <IRAM0_EXCEPTION_MONITOR_0>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - ASSIST_DEBUG_CORE_0_IRAM0_EXCEPTION_MONITOR_1_REG"]
    #[inline(always)]
    pub const fn iram0_exception_monitor_1(self) -> IRAM0_EXCEPTION_MONITOR_1 {
        unsafe { <IRAM0_EXCEPTION_MONITOR_1>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - ASSIST_DEBUG_CORE_0_DRAM0_EXCEPTION_MONITOR_0_REG"]
    #[inline(always)]
    pub const fn dram0_exception_monitor_0(self) -> DRAM0_EXCEPTION_MONITOR_0 {
        unsafe { <DRAM0_EXCEPTION_MONITOR_0>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - ASSIST_DEBUG_CORE_0_DRAM0_EXCEPTION_MONITOR_1_REG"]
    #[inline(always)]
    pub const fn dram0_exception_monitor_1(self) -> DRAM0_EXCEPTION_MONITOR_1 {
        unsafe { <DRAM0_EXCEPTION_MONITOR_1>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - ASSIST_DEBUG_CORE_0_DRAM0_EXCEPTION_MONITOR_1_REG"]
    #[inline(always)]
    pub const fn dram0_exception_monitor_2(self) -> DRAM0_EXCEPTION_MONITOR_2 {
        unsafe { <DRAM0_EXCEPTION_MONITOR_2>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - ASSIST_DEBUG_CORE_0_DRAM0_EXCEPTION_MONITOR_3_REG"]
    #[inline(always)]
    pub const fn dram0_exception_monitor_3(self) -> DRAM0_EXCEPTION_MONITOR_3 {
        unsafe { <DRAM0_EXCEPTION_MONITOR_3>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x94 - ASSIST_DEBUG_CORE_0_LASTPC_BEFORE_EXCEPTION"]
    #[inline(always)]
    pub const fn lastpc_before_exception(self) -> LASTPC_BEFORE_EXCEPTION {
        unsafe { <LASTPC_BEFORE_EXCEPTION>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - ASSIST_DEBUG_CORE_0_DEBUG_MODE"]
    #[inline(always)]
    pub const fn debug_mode(self) -> DEBUG_MODE {
        unsafe { <DEBUG_MODE>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
}
#[doc = "ASSIST_DEBUG_CORE_0_DEBUG_MODE\n\nRead-only, reset value `0`. Fields: [`R`](debug_mode::R)."]
pub type DEBUG_MODE = crate::Reg<debug_mode::DEBUG_MODE_SPEC>;
#[doc = "ASSIST_DEBUG_CORE_0_DEBUG_MODE"]
pub mod debug_mode;
#[doc = "ASSIST_DEBUG_CORE_0_AREA_DRAM0_0_MAX_REG\n\nRead-write, reset value `0`. Fields: [`R`](area_dram0_0_max::R), [`W`](area_dram0_0_max::W)."]
pub type AREA_DRAM0_0_MAX = crate::Reg<area_dram0_0_max::AREA_DRAM0_0_MAX_SPEC>;
#[doc = "ASSIST_DEBUG_CORE_0_AREA_DRAM0_0_MAX_REG"]
pub mod area_dram0_0_max;
#[doc = "ASSIST_DEBUG_CORE_0_AREA_DRAM0_0_MIN_REG\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](area_dram0_0_min::R), [`W`](area_dram0_0_min::W)."]
pub type AREA_DRAM0_0_MIN = crate::Reg<area_dram0_0_min::AREA_DRAM0_0_MIN_SPEC>;
#[doc = "ASSIST_DEBUG_CORE_0_AREA_DRAM0_0_MIN_REG"]
pub mod area_dram0_0_min;
#[doc = "ASSIST_DEBUG_CORE_0_AREA_DRAM0_1_MAX_REG\n\nRead-write, reset value `0`. Fields: [`R`](area_dram0_1_max::R), [`W`](area_dram0_1_max::W)."]
pub type AREA_DRAM0_1_MAX = crate::Reg<area_dram0_1_max::AREA_DRAM0_1_MAX_SPEC>;
#[doc = "ASSIST_DEBUG_CORE_0_AREA_DRAM0_1_MAX_REG"]
pub mod area_dram0_1_max;
#[doc = "ASSIST_DEBUG_CORE_0_AREA_DRAM0_1_MIN_REG\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](area_dram0_1_min::R), [`W`](area_dram0_1_min::W)."]
pub type AREA_DRAM0_1_MIN = crate::Reg<area_dram0_1_min::AREA_DRAM0_1_MIN_SPEC>;
#[doc = "ASSIST_DEBUG_CORE_0_AREA_DRAM0_1_MIN_REG"]
pub mod area_dram0_1_min;
#[doc = "ASSIST_DEBUG_CORE_0_AREA_PC_REG\n\nRead-only, reset value `0`. Fields: [`R`](area_pc::R)."]
pub type AREA_PC = crate::Reg<area_pc::AREA_PC_SPEC>;
#[doc = "ASSIST_DEBUG_CORE_0_AREA_PC_REG"]
pub mod area_pc;
#[doc = "ASSIST_DEBUG_CORE_0_AREA_PIF_0_MAX_REG\n\nRead-write, reset value `0`. Fields: [`R`](area_pif_0_max::R), [`W`](area_pif_0_max::W)."]
pub type AREA_PIF_0_MAX = crate::Reg<area_pif_0_max::AREA_PIF_0_MAX_SPEC>;
#[doc = "ASSIST_DEBUG_CORE_0_AREA_PIF_0_MAX_REG"]
pub mod area_pif_0_max;
#[doc = "ASSIST_DEBUG_CORE_0_AREA_PIF_0_MIN_REG\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](area_pif_0_min::R), [`W`](area_pif_0_min::W)."]
pub type AREA_PIF_0_MIN = crate::Reg<area_pif_0_min::AREA_PIF_0_MIN_SPEC>;
#[doc = "ASSIST_DEBUG_CORE_0_AREA_PIF_0_MIN_REG"]
pub mod area_pif_0_min;
#[doc = "ASSIST_DEBUG_CORE_0_AREA_PIF_1_MAX_REG\n\nRead-write, reset value `0`. Fields: [`R`](area_pif_1_max::R), [`W`](area_pif_1_max::W)."]
pub type AREA_PIF_1_MAX = crate::Reg<area_pif_1_max::AREA_PIF_1_MAX_SPEC>;
#[doc = "ASSIST_DEBUG_CORE_0_AREA_PIF_1_MAX_REG"]
pub mod area_pif_1_max;
#[doc = "ASSIST_DEBUG_CORE_0_AREA_PIF_1_MIN_REG\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](area_pif_1_min::R), [`W`](area_pif_1_min::W)."]
pub type AREA_PIF_1_MIN = crate::Reg<area_pif_1_min::AREA_PIF_1_MIN_SPEC>;
#[doc = "ASSIST_DEBUG_CORE_0_AREA_PIF_1_MIN_REG"]
pub mod area_pif_1_min;
#[doc = "ASSIST_DEBUG_CORE_0_AREA_SP_REG\n\nRead-only, reset value `0`. Fields: [`R`](area_sp::R)."]
pub type AREA_SP = crate::Reg<area_sp::AREA_SP_SPEC>;
#[doc = "ASSIST_DEBUG_CORE_0_AREA_SP_REG"]
pub mod area_sp;
#[doc = "ASSIST_DEBUG_CORE_0_DRAM0_EXCEPTION_MONITOR_0_REG\n\nRead-only, reset value `0`. Fields: [`R`](dram0_exception_monitor_0::R)."]
pub type DRAM0_EXCEPTION_MONITOR_0 =
    crate::Reg<dram0_exception_monitor_0::DRAM0_EXCEPTION_MONITOR_0_SPEC>;
#[doc = "ASSIST_DEBUG_CORE_0_DRAM0_EXCEPTION_MONITOR_0_REG"]
pub mod dram0_exception_monitor_0;
#[doc = "ASSIST_DEBUG_CORE_0_DRAM0_EXCEPTION_MONITOR_1_REG\n\nRead-only, reset value `0`. Fields: [`R`](dram0_exception_monitor_1::R)."]
pub type DRAM0_EXCEPTION_MONITOR_1 =
    crate::Reg<dram0_exception_monitor_1::DRAM0_EXCEPTION_MONITOR_1_SPEC>;
#[doc = "ASSIST_DEBUG_CORE_0_DRAM0_EXCEPTION_MONITOR_1_REG"]
pub mod dram0_exception_monitor_1;
#[doc = "ASSIST_DEBUG_CORE_0_DRAM0_EXCEPTION_MONITOR_1_REG\n\nRead-only, reset value `0`. Fields: [`R`](dram0_exception_monitor_2::R)."]
pub type DRAM0_EXCEPTION_MONITOR_2 =
    crate::Reg<dram0_exception_monitor_2::DRAM0_EXCEPTION_MONITOR_2_SPEC>;
#[doc = "ASSIST_DEBUG_CORE_0_DRAM0_EXCEPTION_MONITOR_1_REG"]
pub mod dram0_exception_monitor_2;
#[doc = "ASSIST_DEBUG_CORE_0_DRAM0_EXCEPTION_MONITOR_3_REG\n\nRead-only, reset value `0`. Fields: [`R`](dram0_exception_monitor_3::R)."]
pub type DRAM0_EXCEPTION_MONITOR_3 =
    crate::Reg<dram0_exception_monitor_3::DRAM0_EXCEPTION_MONITOR_3_SPEC>;
#[doc = "ASSIST_DEBUG_CORE_0_DRAM0_EXCEPTION_MONITOR_3_REG"]
pub mod dram0_exception_monitor_3;
#[doc = "ASSIST_DEBUG_CORE_0_INTR_CLR_REG\n\nRead-write, reset value `0`. Fields: [`R`](intr_clr::R), [`W`](intr_clr::W)."]
pub type INTR_CLR = crate::Reg<intr_clr::INTR_CLR_SPEC>;
#[doc = "ASSIST_DEBUG_CORE_0_INTR_CLR_REG"]
pub mod intr_clr;
#[doc = "ASSIST_DEBUG_CORE_0_INTR_ENA_REG\n\nRead-write, reset value `0`. Fields: [`R`](intr_ena::R), [`W`](intr_ena::W)."]
pub type INTR_ENA = crate::Reg<intr_ena::INTR_ENA_SPEC>;
#[doc = "ASSIST_DEBUG_CORE_0_INTR_ENA_REG"]
pub mod intr_ena;
#[doc = "ASSIST_DEBUG_CORE_0_INTR_RAW_REG\n\nRead-only, reset value `0`. Fields: [`R`](intr_raw::R)."]
pub type INTR_RAW = crate::Reg<intr_raw::INTR_RAW_SPEC>;
#[doc = "ASSIST_DEBUG_CORE_0_INTR_RAW_REG"]
pub mod intr_raw;
#[doc = "ASSIST_DEBUG_CORE_0_RCD_PDEBUGSP_REG\n\nRead-only, reset value `0`. Fields: [`R`](iram0_exception_monitor_0::R)."]
pub type IRAM0_EXCEPTION_MONITOR_0 =
    crate::Reg<iram0_exception_monitor_0::IRAM0_EXCEPTION_MONITOR_0_SPEC>;
#[doc = "ASSIST_DEBUG_CORE_0_RCD_PDEBUGSP_REG"]
pub mod iram0_exception_monitor_0;
#[doc = "ASSIST_DEBUG_CORE_0_IRAM0_EXCEPTION_MONITOR_1_REG\n\nRead-only, reset value `0`. Fields: [`R`](iram0_exception_monitor_1::R)."]
pub type IRAM0_EXCEPTION_MONITOR_1 =
    crate::Reg<iram0_exception_monitor_1::IRAM0_EXCEPTION_MONITOR_1_SPEC>;
#[doc = "ASSIST_DEBUG_CORE_0_IRAM0_EXCEPTION_MONITOR_1_REG"]
pub mod iram0_exception_monitor_1;
#[doc = "ASSIST_DEBUG_CORE_0_LASTPC_BEFORE_EXCEPTION\n\nRead-only, reset value `0`. Fields: [`R`](lastpc_before_exception::R)."]
pub type LASTPC_BEFORE_EXCEPTION =
    crate::Reg<lastpc_before_exception::LASTPC_BEFORE_EXCEPTION_SPEC>;
#[doc = "ASSIST_DEBUG_CORE_0_LASTPC_BEFORE_EXCEPTION"]
pub mod lastpc_before_exception;
#[doc = "ASSIST_DEBUG_CORE_0_MONTR_ENA_REG\n\nRead-write, reset value `0`. Fields: [`R`](montr_ena::R), [`W`](montr_ena::W)."]
pub type MONTR_ENA = crate::Reg<montr_ena::MONTR_ENA_SPEC>;
#[doc = "ASSIST_DEBUG_CORE_0_MONTR_ENA_REG"]
pub mod montr_ena;
#[doc = "ASSIST_DEBUG_CORE_0_RCD_EN_REG\n\nRead-write, reset value `0`. Fields: [`R`](rcd_en::R), [`W`](rcd_en::W)."]
pub type RCD_EN = crate::Reg<rcd_en::RCD_EN_SPEC>;
#[doc = "ASSIST_DEBUG_CORE_0_RCD_EN_REG"]
pub mod rcd_en;
#[doc = "ASSIST_DEBUG_CORE_0_RCD_PDEBUGPC_REG\n\nRead-only, reset value `0`. Fields: [`R`](rcd_pdebugpc::R)."]
pub type RCD_PDEBUGPC = crate::Reg<rcd_pdebugpc::RCD_PDEBUGPC_SPEC>;
#[doc = "ASSIST_DEBUG_CORE_0_RCD_PDEBUGPC_REG"]
pub mod rcd_pdebugpc;
#[doc = "ASSIST_DEBUG_CORE_0_RCD_PDEBUGSP_REG\n\nRead-only, reset value `0`. Fields: [`R`](rcd_pdebugsp::R)."]
pub type RCD_PDEBUGSP = crate::Reg<rcd_pdebugsp::RCD_PDEBUGSP_SPEC>;
#[doc = "ASSIST_DEBUG_CORE_0_RCD_PDEBUGSP_REG"]
pub mod rcd_pdebugsp;
#[doc = "ASSIST_DEBUG_CORE_0_SP_MAX_REG\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](sp_max::R), [`W`](sp_max::W)."]
pub type SP_MAX = crate::Reg<sp_max::SP_MAX_SPEC>;
#[doc = "ASSIST_DEBUG_CORE_0_SP_MAX_REG"]
pub mod sp_max;
#[doc = "ASSIST_DEBUG_CORE_0_SP_MIN_REG\n\nRead-write, reset value `0`. Fields: [`R`](sp_min::R), [`W`](sp_min::W)."]
pub type SP_MIN = crate::Reg<sp_min::SP_MIN_SPEC>;
#[doc = "ASSIST_DEBUG_CORE_0_SP_MIN_REG"]
pub mod sp_min;
#[doc = "ASSIST_DEBUG_CORE_0_SP_PC_REG\n\nRead-only, reset value `0`. Fields: [`R`](sp_pc::R)."]
pub type SP_PC = crate::Reg<sp_pc::SP_PC_SPEC>;
#[doc = "ASSIST_DEBUG_CORE_0_SP_PC_REG"]
pub mod sp_pc;
