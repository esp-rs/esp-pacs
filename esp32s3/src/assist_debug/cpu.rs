#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Cluster CPU%s, containing CORE_?_AREA_DRAM0_0_MAX, CORE_?_AREA_DRAM0_0_MIN, CORE_?_AREA_DRAM0_1_MAX, CORE_?_AREA_DRAM0_1_MIN, CORE_?_AREA_PIF_0_MAX, CORE_?_AREA_PIF_0_MIN, CORE_?_AREA_PIF_1_MAX, CORE_?_AREA_PIF_1_MIN, CORE_?_DRAM0_EXCEPTION_MONITOR_0, CORE_?_DRAM0_EXCEPTION_MONITOR_1, CORE_?_DRAM0_EXCEPTION_MONITOR_2, CORE_?_DRAM0_EXCEPTION_MONITOR_3, CORE_?_DRAM0_EXCEPTION_MONITOR_4, CORE_?_DRAM0_EXCEPTION_MONITOR_5, CORE_?_INTR_CLR, CORE_?_INTR_ENA, CORE_?_INTR_RAW, CORE_?_IRAM0_EXCEPTION_MONITOR_0, CORE_?_IRAM0_EXCEPTION_MONITOR_1, CORE_?_MONTR_ENA, CORE_?_RCD_PDEBUGDATA, CORE_?_RCD_PDEBUGENABLE, CORE_?_RCD_PDEBUGINST, CORE_?_RCD_PDEBUGLS0ADDR, CORE_?_RCD_PDEBUGLS0DATA, CORE_?_RCD_PDEBUGLS0STAT, CORE_?_RCD_PDEBUGPC, CORE_?_RCD_PDEBUGSTATUS, CORE_?_RCD_RECORDING, CORE_?_RCD_SP, CORE_?_SP_MAX, CORE_?_SP_MIN, CORE_?_SP_PC, CORE_?_SP_UNSTABLE"]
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
    #[doc = "0x0c - core0 monitor interrupt clr register"]
    #[inline(always)]
    pub const fn intr_clr(self) -> INTR_CLR {
        unsafe { <INTR_CLR>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - core0 dram0 region0 addr configuration register"]
    #[inline(always)]
    pub const fn area_dram0_0_min(self) -> AREA_DRAM0_0_MIN {
        unsafe { <AREA_DRAM0_0_MIN>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - core0 dram0 region0 addr configuration register"]
    #[inline(always)]
    pub const fn area_dram0_0_max(self) -> AREA_DRAM0_0_MAX {
        unsafe { <AREA_DRAM0_0_MAX>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - core0 dram0 region1 addr configuration register"]
    #[inline(always)]
    pub const fn area_dram0_1_min(self) -> AREA_DRAM0_1_MIN {
        unsafe { <AREA_DRAM0_1_MIN>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - core0 dram0 region1 addr configuration register"]
    #[inline(always)]
    pub const fn area_dram0_1_max(self) -> AREA_DRAM0_1_MAX {
        unsafe { <AREA_DRAM0_1_MAX>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - core0 PIF region0 addr configuration register"]
    #[inline(always)]
    pub const fn area_pif_0_min(self) -> AREA_PIF_0_MIN {
        unsafe { <AREA_PIF_0_MIN>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - core0 PIF region0 addr configuration register"]
    #[inline(always)]
    pub const fn area_pif_0_max(self) -> AREA_PIF_0_MAX {
        unsafe { <AREA_PIF_0_MAX>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - core0 PIF region1 addr configuration register"]
    #[inline(always)]
    pub const fn area_pif_1_min(self) -> AREA_PIF_1_MIN {
        unsafe { <AREA_PIF_1_MIN>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - core0 PIF region1 addr configuration register"]
    #[inline(always)]
    pub const fn area_pif_1_max(self) -> AREA_PIF_1_MAX {
        unsafe { <AREA_PIF_1_MAX>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x38 - core0 sp unstable configuration register"]
    #[inline(always)]
    pub const fn sp_unstable(self) -> SP_UNSTABLE {
        unsafe { <SP_UNSTABLE>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - core0 sp region configuration regsiter"]
    #[inline(always)]
    pub const fn sp_min(self) -> SP_MIN {
        unsafe { <SP_MIN>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - core0 sp region configuration regsiter"]
    #[inline(always)]
    pub const fn sp_max(self) -> SP_MAX {
        unsafe { <SP_MAX>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - core0 sp pc status register"]
    #[inline(always)]
    pub const fn sp_pc(self) -> SP_PC {
        unsafe { <SP_PC>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - core0 pdebug configuration register"]
    #[inline(always)]
    pub const fn rcd_pdebugenable(self) -> RCD_PDEBUGENABLE {
        unsafe { <RCD_PDEBUGENABLE>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - core0 pdebug status register"]
    #[inline(always)]
    pub const fn rcd_recording(self) -> RCD_RECORDING {
        unsafe { <RCD_RECORDING>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - core0 pdebug status register"]
    #[inline(always)]
    pub const fn rcd_pdebuginst(self) -> RCD_PDEBUGINST {
        unsafe { <RCD_PDEBUGINST>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - core0 pdebug status register"]
    #[inline(always)]
    pub const fn rcd_pdebugstatus(self) -> RCD_PDEBUGSTATUS {
        unsafe { <RCD_PDEBUGSTATUS>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - core0 pdebug status register"]
    #[inline(always)]
    pub const fn rcd_pdebugdata(self) -> RCD_PDEBUGDATA {
        unsafe { <RCD_PDEBUGDATA>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - core0 pdebug status register"]
    #[inline(always)]
    pub const fn rcd_pdebugpc(self) -> RCD_PDEBUGPC {
        unsafe { <RCD_PDEBUGPC>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - core0 pdebug status register"]
    #[inline(always)]
    pub const fn rcd_pdebugls0stat(self) -> RCD_PDEBUGLS0STAT {
        unsafe { <RCD_PDEBUGLS0STAT>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - core0 pdebug status register"]
    #[inline(always)]
    pub const fn rcd_pdebugls0addr(self) -> RCD_PDEBUGLS0ADDR {
        unsafe { <RCD_PDEBUGLS0ADDR>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - core0 pdebug status register"]
    #[inline(always)]
    pub const fn rcd_pdebugls0data(self) -> RCD_PDEBUGLS0DATA {
        unsafe { <RCD_PDEBUGLS0DATA>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - core0 pdebug status register"]
    #[inline(always)]
    pub const fn rcd_sp(self) -> RCD_SP {
        unsafe { <RCD_SP>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - core0 bus busy status regsiter"]
    #[inline(always)]
    pub const fn iram0_exception_monitor_0(self) -> IRAM0_EXCEPTION_MONITOR_0 {
        unsafe { <IRAM0_EXCEPTION_MONITOR_0>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - core0 bus busy status regsiter"]
    #[inline(always)]
    pub const fn iram0_exception_monitor_1(self) -> IRAM0_EXCEPTION_MONITOR_1 {
        unsafe { <IRAM0_EXCEPTION_MONITOR_1>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - core0 bus busy status regsiter"]
    #[inline(always)]
    pub const fn dram0_exception_monitor_0(self) -> DRAM0_EXCEPTION_MONITOR_0 {
        unsafe { <DRAM0_EXCEPTION_MONITOR_0>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - core0 bus busy status regsiter"]
    #[inline(always)]
    pub const fn dram0_exception_monitor_1(self) -> DRAM0_EXCEPTION_MONITOR_1 {
        unsafe { <DRAM0_EXCEPTION_MONITOR_1>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - core0 bus busy status regsiter"]
    #[inline(always)]
    pub const fn dram0_exception_monitor_2(self) -> DRAM0_EXCEPTION_MONITOR_2 {
        unsafe { <DRAM0_EXCEPTION_MONITOR_2>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - core0 bus busy status regsiter"]
    #[inline(always)]
    pub const fn dram0_exception_monitor_3(self) -> DRAM0_EXCEPTION_MONITOR_3 {
        unsafe { <DRAM0_EXCEPTION_MONITOR_3>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - core0 bus busy configuration regsiter"]
    #[inline(always)]
    pub const fn dram0_exception_monitor_4(self) -> DRAM0_EXCEPTION_MONITOR_4 {
        unsafe { <DRAM0_EXCEPTION_MONITOR_4>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - core0 bus busy configuration regsiter"]
    #[inline(always)]
    pub const fn dram0_exception_monitor_5(self) -> DRAM0_EXCEPTION_MONITOR_5 {
        unsafe { <DRAM0_EXCEPTION_MONITOR_5>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
}
#[doc = "core0 dram0 region0 addr configuration register\n\nRead-write, reset value `0`. Fields: [`R`](area_dram0_0_max::R), [`W`](area_dram0_0_max::W)."]
pub type AREA_DRAM0_0_MAX = crate::Reg<area_dram0_0_max::AREA_DRAM0_0_MAX_SPEC>;
#[doc = "core0 dram0 region0 addr configuration register"]
pub mod area_dram0_0_max;
#[doc = "core0 dram0 region0 addr configuration register\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](area_dram0_0_min::R), [`W`](area_dram0_0_min::W)."]
pub type AREA_DRAM0_0_MIN = crate::Reg<area_dram0_0_min::AREA_DRAM0_0_MIN_SPEC>;
#[doc = "core0 dram0 region0 addr configuration register"]
pub mod area_dram0_0_min;
#[doc = "core0 dram0 region1 addr configuration register\n\nRead-write, reset value `0`. Fields: [`R`](area_dram0_1_max::R), [`W`](area_dram0_1_max::W)."]
pub type AREA_DRAM0_1_MAX = crate::Reg<area_dram0_1_max::AREA_DRAM0_1_MAX_SPEC>;
#[doc = "core0 dram0 region1 addr configuration register"]
pub mod area_dram0_1_max;
#[doc = "core0 dram0 region1 addr configuration register\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](area_dram0_1_min::R), [`W`](area_dram0_1_min::W)."]
pub type AREA_DRAM0_1_MIN = crate::Reg<area_dram0_1_min::AREA_DRAM0_1_MIN_SPEC>;
#[doc = "core0 dram0 region1 addr configuration register"]
pub mod area_dram0_1_min;
#[doc = "core0 PIF region0 addr configuration register\n\nRead-write, reset value `0`. Fields: [`R`](area_pif_0_max::R), [`W`](area_pif_0_max::W)."]
pub type AREA_PIF_0_MAX = crate::Reg<area_pif_0_max::AREA_PIF_0_MAX_SPEC>;
#[doc = "core0 PIF region0 addr configuration register"]
pub mod area_pif_0_max;
#[doc = "core0 PIF region0 addr configuration register\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](area_pif_0_min::R), [`W`](area_pif_0_min::W)."]
pub type AREA_PIF_0_MIN = crate::Reg<area_pif_0_min::AREA_PIF_0_MIN_SPEC>;
#[doc = "core0 PIF region0 addr configuration register"]
pub mod area_pif_0_min;
#[doc = "core0 PIF region1 addr configuration register\n\nRead-write, reset value `0`. Fields: [`R`](area_pif_1_max::R), [`W`](area_pif_1_max::W)."]
pub type AREA_PIF_1_MAX = crate::Reg<area_pif_1_max::AREA_PIF_1_MAX_SPEC>;
#[doc = "core0 PIF region1 addr configuration register"]
pub mod area_pif_1_max;
#[doc = "core0 PIF region1 addr configuration register\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](area_pif_1_min::R), [`W`](area_pif_1_min::W)."]
pub type AREA_PIF_1_MIN = crate::Reg<area_pif_1_min::AREA_PIF_1_MIN_SPEC>;
#[doc = "core0 PIF region1 addr configuration register"]
pub mod area_pif_1_min;
#[doc = "core0 bus busy status regsiter\n\nRead-only, reset value `0`. Fields: [`R`](dram0_exception_monitor_0::R)."]
pub type DRAM0_EXCEPTION_MONITOR_0 =
    crate::Reg<dram0_exception_monitor_0::DRAM0_EXCEPTION_MONITOR_0_SPEC>;
#[doc = "core0 bus busy status regsiter"]
pub mod dram0_exception_monitor_0;
#[doc = "core0 bus busy status regsiter\n\nRead-only, reset value `0`. Fields: [`R`](dram0_exception_monitor_1::R)."]
pub type DRAM0_EXCEPTION_MONITOR_1 =
    crate::Reg<dram0_exception_monitor_1::DRAM0_EXCEPTION_MONITOR_1_SPEC>;
#[doc = "core0 bus busy status regsiter"]
pub mod dram0_exception_monitor_1;
#[doc = "core0 bus busy status regsiter\n\nRead-only, reset value `0xffff_ffff`. Fields: [`R`](dram0_exception_monitor_2::R)."]
pub type DRAM0_EXCEPTION_MONITOR_2 =
    crate::Reg<dram0_exception_monitor_2::DRAM0_EXCEPTION_MONITOR_2_SPEC>;
#[doc = "core0 bus busy status regsiter"]
pub mod dram0_exception_monitor_2;
#[doc = "core0 bus busy status regsiter\n\nRead-only, reset value `0`. Fields: [`R`](dram0_exception_monitor_3::R)."]
pub type DRAM0_EXCEPTION_MONITOR_3 =
    crate::Reg<dram0_exception_monitor_3::DRAM0_EXCEPTION_MONITOR_3_SPEC>;
#[doc = "core0 bus busy status regsiter"]
pub mod dram0_exception_monitor_3;
#[doc = "core0 bus busy configuration regsiter\n\nRead-only, reset value `0`. Fields: [`R`](dram0_exception_monitor_4::R)."]
pub type DRAM0_EXCEPTION_MONITOR_4 =
    crate::Reg<dram0_exception_monitor_4::DRAM0_EXCEPTION_MONITOR_4_SPEC>;
#[doc = "core0 bus busy configuration regsiter"]
pub mod dram0_exception_monitor_4;
#[doc = "core0 bus busy configuration regsiter\n\nRead-only, reset value `0xffff_ffff`. Fields: [`R`](dram0_exception_monitor_5::R)."]
pub type DRAM0_EXCEPTION_MONITOR_5 =
    crate::Reg<dram0_exception_monitor_5::DRAM0_EXCEPTION_MONITOR_5_SPEC>;
#[doc = "core0 bus busy configuration regsiter"]
pub mod dram0_exception_monitor_5;
#[doc = "core0 monitor interrupt clr register\n\nRead-write, reset value `0`. Fields: [`R`](intr_clr::R), [`W`](intr_clr::W)."]
pub type INTR_CLR = crate::Reg<intr_clr::INTR_CLR_SPEC>;
#[doc = "core0 monitor interrupt clr register"]
pub mod intr_clr;
#[doc = "core0 monitor interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](intr_ena::R), [`W`](intr_ena::W)."]
pub type INTR_ENA = crate::Reg<intr_ena::INTR_ENA_SPEC>;
#[doc = "core0 monitor interrupt enable register"]
pub mod intr_ena;
#[doc = "core0 monitor interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](intr_raw::R)."]
pub type INTR_RAW = crate::Reg<intr_raw::INTR_RAW_SPEC>;
#[doc = "core0 monitor interrupt status register"]
pub mod intr_raw;
#[doc = "core0 bus busy status regsiter\n\nRead-only, reset value `0`. Fields: [`R`](iram0_exception_monitor_0::R)."]
pub type IRAM0_EXCEPTION_MONITOR_0 =
    crate::Reg<iram0_exception_monitor_0::IRAM0_EXCEPTION_MONITOR_0_SPEC>;
#[doc = "core0 bus busy status regsiter"]
pub mod iram0_exception_monitor_0;
#[doc = "core0 bus busy status regsiter\n\nRead-only, reset value `0`. Fields: [`R`](iram0_exception_monitor_1::R)."]
pub type IRAM0_EXCEPTION_MONITOR_1 =
    crate::Reg<iram0_exception_monitor_1::IRAM0_EXCEPTION_MONITOR_1_SPEC>;
#[doc = "core0 bus busy status regsiter"]
pub mod iram0_exception_monitor_1;
#[doc = "core0 monitor enable configuration register\n\nRead-write, reset value `0`. Fields: [`R`](montr_ena::R), [`W`](montr_ena::W)."]
pub type MONTR_ENA = crate::Reg<montr_ena::MONTR_ENA_SPEC>;
#[doc = "core0 monitor enable configuration register"]
pub mod montr_ena;
#[doc = "core0 pdebug status register\n\nRead-only, reset value `0`. Fields: [`R`](rcd_pdebugdata::R)."]
pub type RCD_PDEBUGDATA = crate::Reg<rcd_pdebugdata::RCD_PDEBUGDATA_SPEC>;
#[doc = "core0 pdebug status register"]
pub mod rcd_pdebugdata;
#[doc = "core0 pdebug configuration register\n\nRead-write, reset value `0`. Fields: [`R`](rcd_pdebugenable::R), [`W`](rcd_pdebugenable::W)."]
pub type RCD_PDEBUGENABLE = crate::Reg<rcd_pdebugenable::RCD_PDEBUGENABLE_SPEC>;
#[doc = "core0 pdebug configuration register"]
pub mod rcd_pdebugenable;
#[doc = "core0 pdebug status register\n\nRead-only, reset value `0`. Fields: [`R`](rcd_pdebuginst::R)."]
pub type RCD_PDEBUGINST = crate::Reg<rcd_pdebuginst::RCD_PDEBUGINST_SPEC>;
#[doc = "core0 pdebug status register"]
pub mod rcd_pdebuginst;
#[doc = "core0 pdebug status register\n\nRead-only, reset value `0`. Fields: [`R`](rcd_pdebugls0addr::R)."]
pub type RCD_PDEBUGLS0ADDR = crate::Reg<rcd_pdebugls0addr::RCD_PDEBUGLS0ADDR_SPEC>;
#[doc = "core0 pdebug status register"]
pub mod rcd_pdebugls0addr;
#[doc = "core0 pdebug status register\n\nRead-only, reset value `0`. Fields: [`R`](rcd_pdebugls0data::R)."]
pub type RCD_PDEBUGLS0DATA = crate::Reg<rcd_pdebugls0data::RCD_PDEBUGLS0DATA_SPEC>;
#[doc = "core0 pdebug status register"]
pub mod rcd_pdebugls0data;
#[doc = "core0 pdebug status register\n\nRead-only, reset value `0`. Fields: [`R`](rcd_pdebugls0stat::R)."]
pub type RCD_PDEBUGLS0STAT = crate::Reg<rcd_pdebugls0stat::RCD_PDEBUGLS0STAT_SPEC>;
#[doc = "core0 pdebug status register"]
pub mod rcd_pdebugls0stat;
#[doc = "core0 pdebug status register\n\nRead-only, reset value `0`. Fields: [`R`](rcd_pdebugpc::R)."]
pub type RCD_PDEBUGPC = crate::Reg<rcd_pdebugpc::RCD_PDEBUGPC_SPEC>;
#[doc = "core0 pdebug status register"]
pub mod rcd_pdebugpc;
#[doc = "core0 pdebug status register\n\nRead-only, reset value `0`. Fields: [`R`](rcd_pdebugstatus::R)."]
pub type RCD_PDEBUGSTATUS = crate::Reg<rcd_pdebugstatus::RCD_PDEBUGSTATUS_SPEC>;
#[doc = "core0 pdebug status register"]
pub mod rcd_pdebugstatus;
#[doc = "core0 pdebug status register\n\nRead-write, reset value `0`. Fields: [`R`](rcd_recording::R), [`W`](rcd_recording::W)."]
pub type RCD_RECORDING = crate::Reg<rcd_recording::RCD_RECORDING_SPEC>;
#[doc = "core0 pdebug status register"]
pub mod rcd_recording;
#[doc = "core0 pdebug status register\n\nRead-only, reset value `0`. Fields: [`R`](rcd_sp::R)."]
pub type RCD_SP = crate::Reg<rcd_sp::RCD_SP_SPEC>;
#[doc = "core0 pdebug status register"]
pub mod rcd_sp;
#[doc = "core0 sp region configuration regsiter\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](sp_max::R), [`W`](sp_max::W)."]
pub type SP_MAX = crate::Reg<sp_max::SP_MAX_SPEC>;
#[doc = "core0 sp region configuration regsiter"]
pub mod sp_max;
#[doc = "core0 sp region configuration regsiter\n\nRead-write, reset value `0`. Fields: [`R`](sp_min::R), [`W`](sp_min::W)."]
pub type SP_MIN = crate::Reg<sp_min::SP_MIN_SPEC>;
#[doc = "core0 sp region configuration regsiter"]
pub mod sp_min;
#[doc = "core0 sp pc status register\n\nRead-only, reset value `0`. Fields: [`R`](sp_pc::R)."]
pub type SP_PC = crate::Reg<sp_pc::SP_PC_SPEC>;
#[doc = "core0 sp pc status register"]
pub mod sp_pc;
#[doc = "core0 sp unstable configuration register\n\nRead-write, reset value `0x0b`. Fields: [`R`](sp_unstable::R), [`W`](sp_unstable::W)."]
pub type SP_UNSTABLE = crate::Reg<sp_unstable::SP_UNSTABLE_SPEC>;
#[doc = "core0 sp unstable configuration register"]
pub mod sp_unstable;
