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
    #[doc = "0x00 - Region filter enable register"]
    #[inline(always)]
    pub const fn region_filter_en(self) -> REGION_FILTER_EN {
        unsafe { <REGION_FILTER_EN>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04..0x44 - Region address register"]
    #[inline(always)]
    pub const fn region_addr_start(self, n: usize) -> REGION_ADDR_START {
        #[allow(clippy::no_effect)]
        [(); 16][n];
        unsafe { <REGION_ADDR_START>::from_ptr(self.ptr.wrapping_add(4 + n * 12).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x04..0x44 - Region address register"]
    #[inline(always)]
    pub fn region_addr_start_iter(self) -> crate::ArrayIter<REGION_ADDR_START> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(4), 12, 16) }
    }
    #[doc = "0x08..0x48 - Region address register"]
    #[inline(always)]
    pub const fn region_addr_end(self, n: usize) -> REGION_ADDR_END {
        #[allow(clippy::no_effect)]
        [(); 16][n];
        unsafe { <REGION_ADDR_END>::from_ptr(self.ptr.wrapping_add(8 + n * 12).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x08..0x48 - Region address register"]
    #[inline(always)]
    pub fn region_addr_end_iter(self) -> crate::ArrayIter<REGION_ADDR_END> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(8), 12, 16) }
    }
    #[doc = "0x0c..0x4c - Region access authority attribute register"]
    #[inline(always)]
    pub const fn region_attr(self, n: usize) -> REGION_ATTR {
        #[allow(clippy::no_effect)]
        [(); 16][n];
        unsafe { <REGION_ATTR>::from_ptr(self.ptr.wrapping_add(12 + n * 12).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x0c..0x4c - Region access authority attribute register"]
    #[inline(always)]
    pub fn region_attr_iter(self) -> crate::ArrayIter<REGION_ATTR> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(12), 12, 16) }
    }
    #[doc = "0xc4 - APM function control register"]
    #[inline(always)]
    pub const fn func_ctrl(self) -> FUNC_CTRL {
        unsafe { <FUNC_CTRL>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - M0 status register"]
    #[inline(always)]
    pub const fn m0_status(self) -> M0_STATUS {
        unsafe { <M0_STATUS>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - M0 status clear register"]
    #[inline(always)]
    pub const fn m0_status_clr(self) -> M0_STATUS_CLR {
        unsafe { <M0_STATUS_CLR>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd0 - M0 exception_info0 register"]
    #[inline(always)]
    pub const fn m0_exception_info0(self) -> M0_EXCEPTION_INFO0 {
        unsafe { <M0_EXCEPTION_INFO0>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0xd4 - M0 exception_info1 register"]
    #[inline(always)]
    pub const fn m0_exception_info1(self) -> M0_EXCEPTION_INFO1 {
        unsafe { <M0_EXCEPTION_INFO1>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0xd8 - M1 status register"]
    #[inline(always)]
    pub const fn m1_status(self) -> M1_STATUS {
        unsafe { <M1_STATUS>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0xdc - M1 status clear register"]
    #[inline(always)]
    pub const fn m1_status_clr(self) -> M1_STATUS_CLR {
        unsafe { <M1_STATUS_CLR>::from_ptr(self.ptr.wrapping_add(220).cast()) }
    }
    #[doc = "0xe0 - M1 exception_info0 register"]
    #[inline(always)]
    pub const fn m1_exception_info0(self) -> M1_EXCEPTION_INFO0 {
        unsafe { <M1_EXCEPTION_INFO0>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0xe4 - M1 exception_info1 register"]
    #[inline(always)]
    pub const fn m1_exception_info1(self) -> M1_EXCEPTION_INFO1 {
        unsafe { <M1_EXCEPTION_INFO1>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - M2 status register"]
    #[inline(always)]
    pub const fn m2_status(self) -> M2_STATUS {
        unsafe { <M2_STATUS>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xec - M2 status clear register"]
    #[inline(always)]
    pub const fn m2_status_clr(self) -> M2_STATUS_CLR {
        unsafe { <M2_STATUS_CLR>::from_ptr(self.ptr.wrapping_add(236).cast()) }
    }
    #[doc = "0xf0 - M2 exception_info0 register"]
    #[inline(always)]
    pub const fn m2_exception_info0(self) -> M2_EXCEPTION_INFO0 {
        unsafe { <M2_EXCEPTION_INFO0>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
    #[doc = "0xf4 - M2 exception_info1 register"]
    #[inline(always)]
    pub const fn m2_exception_info1(self) -> M2_EXCEPTION_INFO1 {
        unsafe { <M2_EXCEPTION_INFO1>::from_ptr(self.ptr.wrapping_add(244).cast()) }
    }
    #[doc = "0xf8 - M3 status register"]
    #[inline(always)]
    pub const fn m3_status(self) -> M3_STATUS {
        unsafe { <M3_STATUS>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0xfc - M3 status clear register"]
    #[inline(always)]
    pub const fn m3_status_clr(self) -> M3_STATUS_CLR {
        unsafe { <M3_STATUS_CLR>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
    #[doc = "0x100 - M3 exception_info0 register"]
    #[inline(always)]
    pub const fn m3_exception_info0(self) -> M3_EXCEPTION_INFO0 {
        unsafe { <M3_EXCEPTION_INFO0>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x104 - M3 exception_info1 register"]
    #[inline(always)]
    pub const fn m3_exception_info1(self) -> M3_EXCEPTION_INFO1 {
        unsafe { <M3_EXCEPTION_INFO1>::from_ptr(self.ptr.wrapping_add(260).cast()) }
    }
    #[doc = "0x108 - M4 status register"]
    #[inline(always)]
    pub const fn m4_status(self) -> M4_STATUS {
        unsafe { <M4_STATUS>::from_ptr(self.ptr.wrapping_add(264).cast()) }
    }
    #[doc = "0x10c - M4 status clear register"]
    #[inline(always)]
    pub const fn m4_status_clr(self) -> M4_STATUS_CLR {
        unsafe { <M4_STATUS_CLR>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x110 - M4 exception_info0 register"]
    #[inline(always)]
    pub const fn m4_exception_info0(self) -> M4_EXCEPTION_INFO0 {
        unsafe { <M4_EXCEPTION_INFO0>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x114 - M4 exception_info1 register"]
    #[inline(always)]
    pub const fn m4_exception_info1(self) -> M4_EXCEPTION_INFO1 {
        unsafe { <M4_EXCEPTION_INFO1>::from_ptr(self.ptr.wrapping_add(276).cast()) }
    }
    #[doc = "0x118 - M5 status register"]
    #[inline(always)]
    pub const fn m5_status(self) -> M5_STATUS {
        unsafe { <M5_STATUS>::from_ptr(self.ptr.wrapping_add(280).cast()) }
    }
    #[doc = "0x11c - M5 status clear register"]
    #[inline(always)]
    pub const fn m5_status_clr(self) -> M5_STATUS_CLR {
        unsafe { <M5_STATUS_CLR>::from_ptr(self.ptr.wrapping_add(284).cast()) }
    }
    #[doc = "0x120 - M5 exception_info0 register"]
    #[inline(always)]
    pub const fn m5_exception_info0(self) -> M5_EXCEPTION_INFO0 {
        unsafe { <M5_EXCEPTION_INFO0>::from_ptr(self.ptr.wrapping_add(288).cast()) }
    }
    #[doc = "0x124 - M5 exception_info1 register"]
    #[inline(always)]
    pub const fn m5_exception_info1(self) -> M5_EXCEPTION_INFO1 {
        unsafe { <M5_EXCEPTION_INFO1>::from_ptr(self.ptr.wrapping_add(292).cast()) }
    }
    #[doc = "0x12c - M6 status register"]
    #[inline(always)]
    pub const fn m6_status(self) -> M6_STATUS {
        unsafe { <M6_STATUS>::from_ptr(self.ptr.wrapping_add(300).cast()) }
    }
    #[doc = "0x130 - M6 status clear register"]
    #[inline(always)]
    pub const fn m6_status_clr(self) -> M6_STATUS_CLR {
        unsafe { <M6_STATUS_CLR>::from_ptr(self.ptr.wrapping_add(304).cast()) }
    }
    #[doc = "0x134 - M6 exception_info0 register"]
    #[inline(always)]
    pub const fn m6_exception_info0(self) -> M6_EXCEPTION_INFO0 {
        unsafe { <M6_EXCEPTION_INFO0>::from_ptr(self.ptr.wrapping_add(308).cast()) }
    }
    #[doc = "0x138 - M6 exception_info1 register"]
    #[inline(always)]
    pub const fn m6_exception_info1(self) -> M6_EXCEPTION_INFO1 {
        unsafe { <M6_EXCEPTION_INFO1>::from_ptr(self.ptr.wrapping_add(312).cast()) }
    }
    #[doc = "0x14c - APM interrupt enable register"]
    #[inline(always)]
    pub const fn int_en(self) -> INT_EN {
        unsafe { <INT_EN>::from_ptr(self.ptr.wrapping_add(332).cast()) }
    }
    #[doc = "0x150 - M6 status clear register"]
    #[inline(always)]
    pub const fn axi_block_en(self) -> AXI_BLOCK_EN {
        unsafe { <AXI_BLOCK_EN>::from_ptr(self.ptr.wrapping_add(336).cast()) }
    }
    #[doc = "0x154 - APM interrupt enable register"]
    #[inline(always)]
    pub const fn bus_err_conf(self) -> BUS_ERR_CONF {
        unsafe { <BUS_ERR_CONF>::from_ptr(self.ptr.wrapping_add(340).cast()) }
    }
    #[doc = "0x3f8 - Clock gating register"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(1016).cast()) }
    }
    #[doc = "0x3fc - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "Region filter enable register\n\nRead-write, reset value `0x01`. Fields: [`R`](region_filter_en::R), [`W`](region_filter_en::W)."]
pub type REGION_FILTER_EN = crate::Reg<region_filter_en::REGION_FILTER_EN_SPEC>;
#[doc = "Region filter enable register"]
pub mod region_filter_en;
#[doc = "Region address register\n\nRead-write, reset value `0`. Fields: [`R`](region_addr_start::R), [`W`](region_addr_start::W)."]
pub type REGION_ADDR_START = crate::Reg<region_addr_start::REGION_ADDR_START_SPEC>;
#[doc = "Region address register"]
pub mod region_addr_start;
#[doc = "Region address register\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](region_addr_end::R), [`W`](region_addr_end::W)."]
pub type REGION_ADDR_END = crate::Reg<region_addr_end::REGION_ADDR_END_SPEC>;
#[doc = "Region address register"]
pub mod region_addr_end;
#[doc = "Region access authority attribute register\n\nRead-write, reset value `0x7000`. Fields: [`R`](region_attr::R), [`W`](region_attr::W)."]
pub type REGION_ATTR = crate::Reg<region_attr::REGION_ATTR_SPEC>;
#[doc = "Region access authority attribute register"]
pub mod region_attr;
#[doc = "APM function control register\n\nRead-write, reset value `0x7f`. Fields: [`R`](func_ctrl::R), [`W`](func_ctrl::W)."]
pub type FUNC_CTRL = crate::Reg<func_ctrl::FUNC_CTRL_SPEC>;
#[doc = "APM function control register"]
pub mod func_ctrl;
#[doc = "M0 status register\n\nRead-only, reset value `0`. Fields: [`R`](m0_status::R)."]
pub type M0_STATUS = crate::Reg<m0_status::M0_STATUS_SPEC>;
#[doc = "M0 status register"]
pub mod m0_status;
#[doc = "M0 status clear register\n\nWrite-only, reset value `0`. Fields: [`W`](m0_status_clr::W)."]
pub type M0_STATUS_CLR = crate::Reg<m0_status_clr::M0_STATUS_CLR_SPEC>;
#[doc = "M0 status clear register"]
pub mod m0_status_clr;
#[doc = "M0 exception_info0 register\n\nRead-only, reset value `0`. Fields: [`R`](m0_exception_info0::R)."]
pub type M0_EXCEPTION_INFO0 = crate::Reg<m0_exception_info0::M0_EXCEPTION_INFO0_SPEC>;
#[doc = "M0 exception_info0 register"]
pub mod m0_exception_info0;
#[doc = "M0 exception_info1 register\n\nRead-only, reset value `0`. Fields: [`R`](m0_exception_info1::R)."]
pub type M0_EXCEPTION_INFO1 = crate::Reg<m0_exception_info1::M0_EXCEPTION_INFO1_SPEC>;
#[doc = "M0 exception_info1 register"]
pub mod m0_exception_info1;
#[doc = "M1 status register\n\nRead-only, reset value `0`. Fields: [`R`](m1_status::R)."]
pub type M1_STATUS = crate::Reg<m1_status::M1_STATUS_SPEC>;
#[doc = "M1 status register"]
pub mod m1_status;
#[doc = "M1 status clear register\n\nWrite-only, reset value `0`. Fields: [`W`](m1_status_clr::W)."]
pub type M1_STATUS_CLR = crate::Reg<m1_status_clr::M1_STATUS_CLR_SPEC>;
#[doc = "M1 status clear register"]
pub mod m1_status_clr;
#[doc = "M1 exception_info0 register\n\nRead-only, reset value `0`. Fields: [`R`](m1_exception_info0::R)."]
pub type M1_EXCEPTION_INFO0 = crate::Reg<m1_exception_info0::M1_EXCEPTION_INFO0_SPEC>;
#[doc = "M1 exception_info0 register"]
pub mod m1_exception_info0;
#[doc = "M1 exception_info1 register\n\nRead-only, reset value `0`. Fields: [`R`](m1_exception_info1::R)."]
pub type M1_EXCEPTION_INFO1 = crate::Reg<m1_exception_info1::M1_EXCEPTION_INFO1_SPEC>;
#[doc = "M1 exception_info1 register"]
pub mod m1_exception_info1;
#[doc = "M2 status register\n\nRead-only, reset value `0`. Fields: [`R`](m2_status::R)."]
pub type M2_STATUS = crate::Reg<m2_status::M2_STATUS_SPEC>;
#[doc = "M2 status register"]
pub mod m2_status;
#[doc = "M2 status clear register\n\nWrite-only, reset value `0`. Fields: [`W`](m2_status_clr::W)."]
pub type M2_STATUS_CLR = crate::Reg<m2_status_clr::M2_STATUS_CLR_SPEC>;
#[doc = "M2 status clear register"]
pub mod m2_status_clr;
#[doc = "M2 exception_info0 register\n\nRead-only, reset value `0`. Fields: [`R`](m2_exception_info0::R)."]
pub type M2_EXCEPTION_INFO0 = crate::Reg<m2_exception_info0::M2_EXCEPTION_INFO0_SPEC>;
#[doc = "M2 exception_info0 register"]
pub mod m2_exception_info0;
#[doc = "M2 exception_info1 register\n\nRead-only, reset value `0`. Fields: [`R`](m2_exception_info1::R)."]
pub type M2_EXCEPTION_INFO1 = crate::Reg<m2_exception_info1::M2_EXCEPTION_INFO1_SPEC>;
#[doc = "M2 exception_info1 register"]
pub mod m2_exception_info1;
#[doc = "M3 status register\n\nRead-only, reset value `0`. Fields: [`R`](m3_status::R)."]
pub type M3_STATUS = crate::Reg<m3_status::M3_STATUS_SPEC>;
#[doc = "M3 status register"]
pub mod m3_status;
#[doc = "M3 status clear register\n\nWrite-only, reset value `0`. Fields: [`W`](m3_status_clr::W)."]
pub type M3_STATUS_CLR = crate::Reg<m3_status_clr::M3_STATUS_CLR_SPEC>;
#[doc = "M3 status clear register"]
pub mod m3_status_clr;
#[doc = "M3 exception_info0 register\n\nRead-only, reset value `0`. Fields: [`R`](m3_exception_info0::R)."]
pub type M3_EXCEPTION_INFO0 = crate::Reg<m3_exception_info0::M3_EXCEPTION_INFO0_SPEC>;
#[doc = "M3 exception_info0 register"]
pub mod m3_exception_info0;
#[doc = "M3 exception_info1 register\n\nRead-only, reset value `0`. Fields: [`R`](m3_exception_info1::R)."]
pub type M3_EXCEPTION_INFO1 = crate::Reg<m3_exception_info1::M3_EXCEPTION_INFO1_SPEC>;
#[doc = "M3 exception_info1 register"]
pub mod m3_exception_info1;
#[doc = "M4 status register\n\nRead-only, reset value `0`. Fields: [`R`](m4_status::R)."]
pub type M4_STATUS = crate::Reg<m4_status::M4_STATUS_SPEC>;
#[doc = "M4 status register"]
pub mod m4_status;
#[doc = "M4 status clear register\n\nWrite-only, reset value `0`. Fields: [`W`](m4_status_clr::W)."]
pub type M4_STATUS_CLR = crate::Reg<m4_status_clr::M4_STATUS_CLR_SPEC>;
#[doc = "M4 status clear register"]
pub mod m4_status_clr;
#[doc = "M4 exception_info0 register\n\nRead-only, reset value `0`. Fields: [`R`](m4_exception_info0::R)."]
pub type M4_EXCEPTION_INFO0 = crate::Reg<m4_exception_info0::M4_EXCEPTION_INFO0_SPEC>;
#[doc = "M4 exception_info0 register"]
pub mod m4_exception_info0;
#[doc = "M4 exception_info1 register\n\nRead-only, reset value `0`. Fields: [`R`](m4_exception_info1::R)."]
pub type M4_EXCEPTION_INFO1 = crate::Reg<m4_exception_info1::M4_EXCEPTION_INFO1_SPEC>;
#[doc = "M4 exception_info1 register"]
pub mod m4_exception_info1;
#[doc = "M5 status register\n\nRead-only, reset value `0`. Fields: [`R`](m5_status::R)."]
pub type M5_STATUS = crate::Reg<m5_status::M5_STATUS_SPEC>;
#[doc = "M5 status register"]
pub mod m5_status;
#[doc = "M5 status clear register\n\nWrite-only, reset value `0`. Fields: [`W`](m5_status_clr::W)."]
pub type M5_STATUS_CLR = crate::Reg<m5_status_clr::M5_STATUS_CLR_SPEC>;
#[doc = "M5 status clear register"]
pub mod m5_status_clr;
#[doc = "M5 exception_info0 register\n\nRead-only, reset value `0`. Fields: [`R`](m5_exception_info0::R)."]
pub type M5_EXCEPTION_INFO0 = crate::Reg<m5_exception_info0::M5_EXCEPTION_INFO0_SPEC>;
#[doc = "M5 exception_info0 register"]
pub mod m5_exception_info0;
#[doc = "M5 exception_info1 register\n\nRead-only, reset value `0`. Fields: [`R`](m5_exception_info1::R)."]
pub type M5_EXCEPTION_INFO1 = crate::Reg<m5_exception_info1::M5_EXCEPTION_INFO1_SPEC>;
#[doc = "M5 exception_info1 register"]
pub mod m5_exception_info1;
#[doc = "M6 status register\n\nRead-only, reset value `0`. Fields: [`R`](m6_status::R)."]
pub type M6_STATUS = crate::Reg<m6_status::M6_STATUS_SPEC>;
#[doc = "M6 status register"]
pub mod m6_status;
#[doc = "M6 status clear register\n\nWrite-only, reset value `0`. Fields: [`W`](m6_status_clr::W)."]
pub type M6_STATUS_CLR = crate::Reg<m6_status_clr::M6_STATUS_CLR_SPEC>;
#[doc = "M6 status clear register"]
pub mod m6_status_clr;
#[doc = "M6 exception_info0 register\n\nRead-only, reset value `0`. Fields: [`R`](m6_exception_info0::R)."]
pub type M6_EXCEPTION_INFO0 = crate::Reg<m6_exception_info0::M6_EXCEPTION_INFO0_SPEC>;
#[doc = "M6 exception_info0 register"]
pub mod m6_exception_info0;
#[doc = "M6 exception_info1 register\n\nRead-only, reset value `0`. Fields: [`R`](m6_exception_info1::R)."]
pub type M6_EXCEPTION_INFO1 = crate::Reg<m6_exception_info1::M6_EXCEPTION_INFO1_SPEC>;
#[doc = "M6 exception_info1 register"]
pub mod m6_exception_info1;
#[doc = "APM interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](int_en::R), [`W`](int_en::W)."]
pub type INT_EN = crate::Reg<int_en::INT_EN_SPEC>;
#[doc = "APM interrupt enable register"]
pub mod int_en;
#[doc = "M6 status clear register\n\nRead-write, reset value `0x01`. Fields: [`R`](axi_block_en::R), [`W`](axi_block_en::W)."]
pub type AXI_BLOCK_EN = crate::Reg<axi_block_en::AXI_BLOCK_EN_SPEC>;
#[doc = "M6 status clear register"]
pub mod axi_block_en;
#[doc = "APM interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](bus_err_conf::R), [`W`](bus_err_conf::W)."]
pub type BUS_ERR_CONF = crate::Reg<bus_err_conf::BUS_ERR_CONF_SPEC>;
#[doc = "APM interrupt enable register"]
pub mod bus_err_conf;
#[doc = "Clock gating register\n\nRead-write, reset value `0x01`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "Clock gating register"]
pub mod clock_gate;
#[doc = "Version control register\n\nRead-write, reset value `0x0250_6260`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "Version control register"]
pub mod date;
