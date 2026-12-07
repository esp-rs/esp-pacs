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
    #[doc = "0x00 - Configures the root clk of LP system"]
    #[inline(always)]
    pub const fn lp_clk_conf(self) -> LP_CLK_CONF {
        unsafe { <LP_CLK_CONF>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Configures the clk gate to pad"]
    #[inline(always)]
    pub const fn lp_clk_po_en(self) -> LP_CLK_PO_EN {
        unsafe { <LP_CLK_PO_EN>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Configure LP root clk source gate"]
    #[inline(always)]
    pub const fn lp_clk_en(self) -> LP_CLK_EN {
        unsafe { <LP_CLK_EN>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Configures the peri of LP system software reset"]
    #[inline(always)]
    pub const fn lp_rst_en(self) -> LP_RST_EN {
        unsafe { <LP_RST_EN>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Represents the reset casue"]
    #[inline(always)]
    pub const fn reset_core0_cause(self) -> RESET_CORE0_CAUSE {
        unsafe { <RESET_CORE0_CAUSE>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - Represents the reset casue"]
    #[inline(always)]
    pub const fn reset_core1_cause(self) -> RESET_CORE1_CAUSE {
        unsafe { <RESET_CORE1_CAUSE>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - Configures CPU reset"]
    #[inline(always)]
    pub const fn cpu_core0_reset(self) -> CPU_CORE0_RESET {
        unsafe { <CPU_CORE0_RESET>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - Configures CPU reset"]
    #[inline(always)]
    pub const fn cpu_core1_reset(self) -> CPU_CORE1_RESET {
        unsafe { <CPU_CORE1_RESET>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Configures the RC_FAST_CLK frequency"]
    #[inline(always)]
    pub const fn fosc_cntl(self) -> FOSC_CNTL {
        unsafe { <FOSC_CNTL>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - Configures the RC_SLOW_CLK frequency"]
    #[inline(always)]
    pub const fn sosc_cntl(self) -> SOSC_CNTL {
        unsafe { <SOSC_CNTL>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Configures the RC32K_CLK frequency"]
    #[inline(always)]
    pub const fn rc32k_cntl(self) -> RC32K_CNTL {
        unsafe { <RC32K_CNTL>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - Configures the clk gate of LP clk to HP system"]
    #[inline(always)]
    pub const fn clk_to_hp(self) -> CLK_TO_HP {
        unsafe { <CLK_TO_HP>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - Configures the LP_MEM clk gate force parameter"]
    #[inline(always)]
    pub const fn lpmem_force(self) -> LPMEM_FORCE {
        unsafe { <LPMEM_FORCE>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - Configures the XTAL32K parameter"]
    #[inline(always)]
    pub const fn xtal32k(self) -> XTAL32K {
        unsafe { <XTAL32K>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - need_des"]
    #[inline(always)]
    pub const fn cali0(self) -> CALI0 {
        unsafe { <CALI0>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - need_des"]
    #[inline(always)]
    pub const fn cali1(self) -> CALI1 {
        unsafe { <CALI1>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - need_des"]
    #[inline(always)]
    pub const fn cali2(self) -> CALI2 {
        unsafe { <CALI2>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - need_des"]
    #[inline(always)]
    pub const fn lpperi(self) -> LPPERI {
        unsafe { <LPPERI>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x3fc - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "Configures the root clk of LP system\n\nRead-write, reset value `0x04`. Fields: [`R`](lp_clk_conf::R), [`W`](lp_clk_conf::W)."]
pub type LP_CLK_CONF = crate::Reg<lp_clk_conf::LP_CLK_CONF_SPEC>;
#[doc = "Configures the root clk of LP system"]
pub mod lp_clk_conf;
#[doc = "Configures the clk gate to pad\n\nRead-write, reset value `0x07ff`. Fields: [`R`](lp_clk_po_en::R), [`W`](lp_clk_po_en::W)."]
pub type LP_CLK_PO_EN = crate::Reg<lp_clk_po_en::LP_CLK_PO_EN_SPEC>;
#[doc = "Configures the clk gate to pad"]
pub mod lp_clk_po_en;
#[doc = "Configure LP root clk source gate\n\nRead-write, reset value `0x7800_0000`. Fields: [`R`](lp_clk_en::R), [`W`](lp_clk_en::W)."]
pub type LP_CLK_EN = crate::Reg<lp_clk_en::LP_CLK_EN_SPEC>;
#[doc = "Configure LP root clk source gate"]
pub mod lp_clk_en;
#[doc = "Configures the peri of LP system software reset\n\nRead-write, reset value `0`. Fields: [`R`](lp_rst_en::R), [`W`](lp_rst_en::W)."]
pub type LP_RST_EN = crate::Reg<lp_rst_en::LP_RST_EN_SPEC>;
#[doc = "Configures the peri of LP system software reset"]
pub mod lp_rst_en;
#[doc = "Represents the reset casue\n\nRead-write, reset value `0x20`. Fields: [`R`](reset_core0_cause::R), [`W`](reset_core0_cause::W)."]
pub type RESET_CORE0_CAUSE = crate::Reg<reset_core0_cause::RESET_CORE0_CAUSE_SPEC>;
#[doc = "Represents the reset casue"]
pub mod reset_core0_cause;
#[doc = "Represents the reset casue\n\nRead-write, reset value `0x20`. Fields: [`R`](reset_core1_cause::R), [`W`](reset_core1_cause::W)."]
pub type RESET_CORE1_CAUSE = crate::Reg<reset_core1_cause::RESET_CORE1_CAUSE_SPEC>;
#[doc = "Represents the reset casue"]
pub mod reset_core1_cause;
#[doc = "Configures CPU reset\n\nRead-write, reset value `0x0460_0000`. Fields: [`R`](cpu_core0_reset::R), [`W`](cpu_core0_reset::W)."]
pub type CPU_CORE0_RESET = crate::Reg<cpu_core0_reset::CPU_CORE0_RESET_SPEC>;
#[doc = "Configures CPU reset"]
pub mod cpu_core0_reset;
#[doc = "Configures CPU reset\n\nRead-write, reset value `0x0460_0000`. Fields: [`R`](cpu_core1_reset::R), [`W`](cpu_core1_reset::W)."]
pub type CPU_CORE1_RESET = crate::Reg<cpu_core1_reset::CPU_CORE1_RESET_SPEC>;
#[doc = "Configures CPU reset"]
pub mod cpu_core1_reset;
#[doc = "Configures the RC_FAST_CLK frequency\n\nRead-write, reset value `0x88c0_0000`. Fields: [`R`](fosc_cntl::R), [`W`](fosc_cntl::W)."]
pub type FOSC_CNTL = crate::Reg<fosc_cntl::FOSC_CNTL_SPEC>;
#[doc = "Configures the RC_FAST_CLK frequency"]
pub mod fosc_cntl;
#[doc = "Configures the RC_SLOW_CLK frequency\n\nRead-write, reset value `0x2800_0000`. Fields: [`R`](sosc_cntl::R), [`W`](sosc_cntl::W)."]
pub type SOSC_CNTL = crate::Reg<sosc_cntl::SOSC_CNTL_SPEC>;
#[doc = "Configures the RC_SLOW_CLK frequency"]
pub mod sosc_cntl;
#[doc = "Configures the RC32K_CLK frequency\n\nRead-write, reset value `0x2b00_0000`. Fields: [`R`](rc32k_cntl::R), [`W`](rc32k_cntl::W)."]
pub type RC32K_CNTL = crate::Reg<rc32k_cntl::RC32K_CNTL_SPEC>;
#[doc = "Configures the RC32K_CLK frequency"]
pub mod rc32k_cntl;
#[doc = "Configures the clk gate of LP clk to HP system\n\nRead-write, reset value `0xf600_0000`. Fields: [`R`](clk_to_hp::R), [`W`](clk_to_hp::W)."]
pub type CLK_TO_HP = crate::Reg<clk_to_hp::CLK_TO_HP_SPEC>;
#[doc = "Configures the clk gate of LP clk to HP system"]
pub mod clk_to_hp;
#[doc = "Configures the LP_MEM clk gate force parameter\n\nRead-write, reset value `0`. Fields: [`R`](lpmem_force::R), [`W`](lpmem_force::W)."]
pub type LPMEM_FORCE = crate::Reg<lpmem_force::LPMEM_FORCE_SPEC>;
#[doc = "Configures the LP_MEM clk gate force parameter"]
pub mod lpmem_force;
#[doc = "Configures the XTAL32K parameter\n\nRead-write, reset value `0x66c0_0000`. Fields: [`R`](xtal32k::R), [`W`](xtal32k::W)."]
pub type XTAL32K = crate::Reg<xtal32k::XTAL32K_SPEC>;
#[doc = "Configures the XTAL32K parameter"]
pub mod xtal32k;
#[doc = "need_des\n\nRead-write, reset value `0x01`. Fields: [`R`](cali0::R), [`W`](cali0::W)."]
pub type CALI0 = crate::Reg<cali0::CALI0_SPEC>;
#[doc = "need_des"]
pub mod cali0;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](cali1::R)."]
pub type CALI1 = crate::Reg<cali1::CALI1_SPEC>;
#[doc = "need_des"]
pub mod cali1;
#[doc = "need_des\n\nRead-write, reset value `0x80ff`. Fields: [`R`](cali2::R), [`W`](cali2::W)."]
pub type CALI2 = crate::Reg<cali2::CALI2_SPEC>;
#[doc = "need_des"]
pub mod cali2;
#[doc = "need_des\n\nRead-write, reset value `0x0800`. Fields: [`R`](lpperi::R), [`W`](lpperi::W)."]
pub type LPPERI = crate::Reg<lpperi::LPPERI_SPEC>;
#[doc = "need_des"]
pub mod lpperi;
pub use crate::dma::{date, DATE};
