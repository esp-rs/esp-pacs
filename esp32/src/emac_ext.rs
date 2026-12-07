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
    #[doc = "0x00 - RMII clock divider setting"]
    #[inline(always)]
    pub const fn ex_clkout_conf(self) -> EX_CLKOUT_CONF {
        unsafe { <EX_CLKOUT_CONF>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - RMII clock half and whole divider settings"]
    #[inline(always)]
    pub const fn ex_oscclk_conf(self) -> EX_OSCCLK_CONF {
        unsafe { <EX_OSCCLK_CONF>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Clock enable and external/internal clock selection"]
    #[inline(always)]
    pub const fn ex_clk_ctrl(self) -> EX_CLK_CTRL {
        unsafe { <EX_CLK_CTRL>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Selection of MII/RMII phy"]
    #[inline(always)]
    pub const fn ex_phyinf_conf(self) -> EX_PHYINF_CONF {
        unsafe { <EX_PHYINF_CONF>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Ethernet RAM power-down enable"]
    #[inline(always)]
    pub const fn pd_sel(self) -> PD_SEL {
        unsafe { <PD_SEL>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0xfc - "]
    #[inline(always)]
    pub const fn ex_date(self) -> EX_DATE {
        unsafe { <EX_DATE>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
}
#[doc = "RMII clock divider setting\n\nRead-write, reset value `0`. Fields: [`R`](ex_clkout_conf::R), [`W`](ex_clkout_conf::W)."]
pub type EX_CLKOUT_CONF = crate::Reg<ex_clkout_conf::EX_CLKOUT_CONF_SPEC>;
#[doc = "RMII clock divider setting"]
pub mod ex_clkout_conf;
#[doc = "RMII clock half and whole divider settings\n\nRead-write, reset value `0`. Fields: [`R`](ex_oscclk_conf::R), [`W`](ex_oscclk_conf::W)."]
pub type EX_OSCCLK_CONF = crate::Reg<ex_oscclk_conf::EX_OSCCLK_CONF_SPEC>;
#[doc = "RMII clock half and whole divider settings"]
pub mod ex_oscclk_conf;
#[doc = "Clock enable and external/internal clock selection\n\nRead-write, reset value `0`. Fields: [`R`](ex_clk_ctrl::R), [`W`](ex_clk_ctrl::W)."]
pub type EX_CLK_CTRL = crate::Reg<ex_clk_ctrl::EX_CLK_CTRL_SPEC>;
#[doc = "Clock enable and external/internal clock selection"]
pub mod ex_clk_ctrl;
#[doc = "Selection of MII/RMII phy\n\nRead-write, reset value `0`. Fields: [`R`](ex_phyinf_conf::R), [`W`](ex_phyinf_conf::W)."]
pub type EX_PHYINF_CONF = crate::Reg<ex_phyinf_conf::EX_PHYINF_CONF_SPEC>;
#[doc = "Selection of MII/RMII phy"]
pub mod ex_phyinf_conf;
#[doc = "Ethernet RAM power-down enable\n\nRead-write, reset value `0`. Fields: [`R`](pd_sel::R), [`W`](pd_sel::W)."]
pub type PD_SEL = crate::Reg<pd_sel::PD_SEL_SPEC>;
#[doc = "Ethernet RAM power-down enable"]
pub mod pd_sel;
pub use crate::apb_ctrl::{date as ex_date, DATE as EX_DATE};
