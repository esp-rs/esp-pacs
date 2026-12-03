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
    #[doc = "0x00 - need_des"]
    #[inline(always)]
    pub const fn lp_clk_conf(self) -> LP_CLK_CONF {
        unsafe { <LP_CLK_CONF>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - need_des"]
    #[inline(always)]
    pub const fn lp_clk_po_en(self) -> LP_CLK_PO_EN {
        unsafe { <LP_CLK_PO_EN>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - need_des"]
    #[inline(always)]
    pub const fn lp_clk_en(self) -> LP_CLK_EN {
        unsafe { <LP_CLK_EN>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - need_des"]
    #[inline(always)]
    pub const fn lp_rst_en(self) -> LP_RST_EN {
        unsafe { <LP_RST_EN>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - need_des"]
    #[inline(always)]
    pub const fn reset_cause(self) -> RESET_CAUSE {
        unsafe { <RESET_CAUSE>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - need_des"]
    #[inline(always)]
    pub const fn cpu_reset(self) -> CPU_RESET {
        unsafe { <CPU_RESET>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - need_des"]
    #[inline(always)]
    pub const fn fosc_cntl(self) -> FOSC_CNTL {
        unsafe { <FOSC_CNTL>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - need_des"]
    #[inline(always)]
    pub const fn rc32k_cntl(self) -> RC32K_CNTL {
        unsafe { <RC32K_CNTL>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - need_des"]
    #[inline(always)]
    pub const fn clk_to_hp(self) -> CLK_TO_HP {
        unsafe { <CLK_TO_HP>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - need_des"]
    #[inline(always)]
    pub const fn lpmem_force(self) -> LPMEM_FORCE {
        unsafe { <LPMEM_FORCE>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - need_des"]
    #[inline(always)]
    pub const fn lpperi(self) -> LPPERI {
        unsafe { <LPPERI>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - need_des"]
    #[inline(always)]
    pub const fn xtal32k(self) -> XTAL32K {
        unsafe { <XTAL32K>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x38 - LP clock calibration register 0"]
    #[inline(always)]
    pub const fn cali0(self) -> CALI0 {
        unsafe { <CALI0>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - LP clock calibration register 1"]
    #[inline(always)]
    pub const fn cali1(self) -> CALI1 {
        unsafe { <CALI1>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - LP clock calibration register 2"]
    #[inline(always)]
    pub const fn cali2(self) -> CALI2 {
        unsafe { <CALI2>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x3fc - need_des"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "need_des\n\nRead-write, reset value `0x04`. Fields: [`R`](lp_clk_conf::R), [`W`](lp_clk_conf::W)."]
pub type LP_CLK_CONF = crate::Reg<lp_clk_conf::LP_CLK_CONF_SPEC>;
#[doc = "need_des"]
pub mod lp_clk_conf;
#[doc = "need_des\n\nRead-write, reset value `0x07ff`. Fields: [`R`](lp_clk_po_en::R), [`W`](lp_clk_po_en::W)."]
pub type LP_CLK_PO_EN = crate::Reg<lp_clk_po_en::LP_CLK_PO_EN_SPEC>;
#[doc = "need_des"]
pub mod lp_clk_po_en;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_clk_en::R), [`W`](lp_clk_en::W)."]
pub type LP_CLK_EN = crate::Reg<lp_clk_en::LP_CLK_EN_SPEC>;
#[doc = "need_des"]
pub mod lp_clk_en;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_rst_en::R), [`W`](lp_rst_en::W)."]
pub type LP_RST_EN = crate::Reg<lp_rst_en::LP_RST_EN_SPEC>;
#[doc = "need_des"]
pub mod lp_rst_en;
#[doc = "need_des\n\nRead-write, reset value `0x20`. Fields: [`R`](reset_cause::R), [`W`](reset_cause::W)."]
pub type RESET_CAUSE = crate::Reg<reset_cause::RESET_CAUSE_SPEC>;
#[doc = "need_des"]
pub mod reset_cause;
#[doc = "need_des\n\nRead-write, reset value `0x0440_0000`. Fields: [`R`](cpu_reset::R), [`W`](cpu_reset::W)."]
pub type CPU_RESET = crate::Reg<cpu_reset::CPU_RESET_SPEC>;
#[doc = "need_des"]
pub mod cpu_reset;
#[doc = "need_des\n\nRead-write, reset value `0x9600_0000`. Fields: [`R`](fosc_cntl::R), [`W`](fosc_cntl::W)."]
pub type FOSC_CNTL = crate::Reg<fosc_cntl::FOSC_CNTL_SPEC>;
#[doc = "need_des"]
pub mod fosc_cntl;
#[doc = "need_des\n\nRead-write, reset value `0xa280_0000`. Fields: [`R`](rc32k_cntl::R), [`W`](rc32k_cntl::W)."]
pub type RC32K_CNTL = crate::Reg<rc32k_cntl::RC32K_CNTL_SPEC>;
#[doc = "need_des"]
pub mod rc32k_cntl;
#[doc = "need_des\n\nRead-write, reset value `0xf000_0000`. Fields: [`R`](clk_to_hp::R), [`W`](clk_to_hp::W)."]
pub type CLK_TO_HP = crate::Reg<clk_to_hp::CLK_TO_HP_SPEC>;
#[doc = "need_des"]
pub mod clk_to_hp;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lpmem_force::R), [`W`](lpmem_force::W)."]
pub type LPMEM_FORCE = crate::Reg<lpmem_force::LPMEM_FORCE_SPEC>;
#[doc = "need_des"]
pub mod lpmem_force;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lpperi::R), [`W`](lpperi::W)."]
pub type LPPERI = crate::Reg<lpperi::LPPERI_SPEC>;
#[doc = "need_des"]
pub mod lpperi;
#[doc = "need_des\n\nRead-write, reset value `0x66c0_0000`. Fields: [`R`](xtal32k::R), [`W`](xtal32k::W)."]
pub type XTAL32K = crate::Reg<xtal32k::XTAL32K_SPEC>;
#[doc = "need_des"]
pub mod xtal32k;
#[doc = "LP clock calibration register 0\n\nRead-write, reset value `0x01`. Fields: [`R`](cali0::R), [`W`](cali0::W)."]
pub type CALI0 = crate::Reg<cali0::CALI0_SPEC>;
#[doc = "LP clock calibration register 0"]
pub mod cali0;
#[doc = "LP clock calibration register 1\n\nRead-only, reset value `0`. Fields: [`R`](cali1::R)."]
pub type CALI1 = crate::Reg<cali1::CALI1_SPEC>;
#[doc = "LP clock calibration register 1"]
pub mod cali1;
#[doc = "LP clock calibration register 2\n\nRead-write, reset value `0x0080_00ff`. Fields: [`R`](cali2::R), [`W`](cali2::W)."]
pub type CALI2 = crate::Reg<cali2::CALI2_SPEC>;
#[doc = "LP clock calibration register 2"]
pub mod cali2;
pub use crate::dma::{date, DATE};
