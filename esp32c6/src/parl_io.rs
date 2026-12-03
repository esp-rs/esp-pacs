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
    #[doc = "0x00 - Parallel RX module configuration register0."]
    #[inline(always)]
    pub const fn rx_cfg0(self) -> RX_CFG0 {
        unsafe { <RX_CFG0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Parallel RX module configuration register1."]
    #[inline(always)]
    pub const fn rx_cfg1(self) -> RX_CFG1 {
        unsafe { <RX_CFG1>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Parallel TX module configuration register0."]
    #[inline(always)]
    pub const fn tx_cfg0(self) -> TX_CFG0 {
        unsafe { <TX_CFG0>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Parallel TX module configuration register1."]
    #[inline(always)]
    pub const fn tx_cfg1(self) -> TX_CFG1 {
        unsafe { <TX_CFG1>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Parallel IO module status register0."]
    #[inline(always)]
    pub const fn st(self) -> ST {
        unsafe { <ST>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - Parallel IO interrupt enable singal configuration register."]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - Parallel IO interrupt raw singal status register."]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - Parallel IO interrupt singal status register."]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Parallel IO interrupt clear singal configuration register."]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x120 - Parallel IO clk configuration register"]
    #[inline(always)]
    pub const fn clk(self) -> CLK {
        unsafe { <CLK>::from_ptr(self.ptr.wrapping_add(288).cast()) }
    }
    #[doc = "0x3fc - Version register."]
    #[inline(always)]
    pub const fn version(self) -> VERSION {
        unsafe { <VERSION>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "Parallel RX module configuration register0.\n\nRead-write, reset value `0`. Fields: [`R`](rx_cfg0::R), [`W`](rx_cfg0::W)."]
pub type RX_CFG0 = crate::Reg<rx_cfg0::RX_CFG0_SPEC>;
#[doc = "Parallel RX module configuration register0."]
pub mod rx_cfg0;
#[doc = "Parallel RX module configuration register1.\n\nRead-write, reset value `0x0fff_f008`. Fields: [`R`](rx_cfg1::R), [`W`](rx_cfg1::W)."]
pub type RX_CFG1 = crate::Reg<rx_cfg1::RX_CFG1_SPEC>;
#[doc = "Parallel RX module configuration register1."]
pub mod rx_cfg1;
#[doc = "Parallel TX module configuration register0.\n\nRead-write, reset value `0`. Fields: [`R`](tx_cfg0::R), [`W`](tx_cfg0::W)."]
pub type TX_CFG0 = crate::Reg<tx_cfg0::TX_CFG0_SPEC>;
#[doc = "Parallel TX module configuration register0."]
pub mod tx_cfg0;
#[doc = "Parallel TX module configuration register1.\n\nRead-write, reset value `0`. Fields: [`R`](tx_cfg1::R), [`W`](tx_cfg1::W)."]
pub type TX_CFG1 = crate::Reg<tx_cfg1::TX_CFG1_SPEC>;
#[doc = "Parallel TX module configuration register1."]
pub mod tx_cfg1;
#[doc = "Parallel IO module status register0.\n\nRead-only, reset value `0`. Fields: [`R`](st::R)."]
pub type ST = crate::Reg<st::ST_SPEC>;
#[doc = "Parallel IO module status register0."]
pub mod st;
#[doc = "Parallel IO interrupt enable singal configuration register.\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "Parallel IO interrupt enable singal configuration register."]
pub mod int_ena;
#[doc = "Parallel IO interrupt raw singal status register.\n\nRead-write, reset value `0`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "Parallel IO interrupt raw singal status register."]
pub mod int_raw;
#[doc = "Parallel IO interrupt singal status register.\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "Parallel IO interrupt singal status register."]
pub mod int_st;
#[doc = "Parallel IO interrupt clear singal configuration register.\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "Parallel IO interrupt clear singal configuration register."]
pub mod int_clr;
#[doc = "Parallel IO clk configuration register\n\nRead-write, reset value `0`. Fields: [`R`](clk::R), [`W`](clk::W)."]
pub type CLK = crate::Reg<clk::CLK_SPEC>;
#[doc = "Parallel IO clk configuration register"]
pub mod clk;
pub use crate::aes::{date as version, DATE as VERSION};
