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
    #[doc = "0x00 - Configure sdio cis content"]
    #[inline(always)]
    pub const fn cfg_data0(self) -> CFG_DATA0 {
        unsafe { <CFG_DATA0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - SDIO configuration register"]
    #[inline(always)]
    pub const fn cfg_data1(self) -> CFG_DATA1 {
        unsafe { <CFG_DATA1>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Timing configuration registers"]
    #[inline(always)]
    pub const fn cfg_timing(self) -> CFG_TIMING {
        unsafe { <CFG_TIMING>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - update sdio configurations"]
    #[inline(always)]
    pub const fn cfg_update(self) -> CFG_UPDATE {
        unsafe { <CFG_UPDATE>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x1c - SDIO configuration register"]
    #[inline(always)]
    pub const fn cfg_data7(self) -> CFG_DATA7 {
        unsafe { <CFG_DATA7>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20..0x40 - SDIO cis configuration register"]
    #[inline(always)]
    pub const fn cis_conf_w(self, n: usize) -> CIS_CONF_W {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <CIS_CONF_W>::from_ptr(self.ptr.wrapping_add(32 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x20..0x40 - SDIO cis configuration register"]
    #[inline(always)]
    pub fn cis_conf_w_iter(self) -> crate::ArrayIter<CIS_CONF_W> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(32), 4, 8) }
    }
    #[doc = "0x40 - SDIO cis configuration register"]
    #[inline(always)]
    pub const fn cfg_data16(self) -> CFG_DATA16 {
        unsafe { <CFG_DATA16>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - configure int to start and end ahead of time in uhs1 mode"]
    #[inline(always)]
    pub const fn cfg_uhs1_int_mode(self) -> CFG_UHS1_INT_MODE {
        unsafe { <CFG_UHS1_INT_MODE>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x54 - func0 config0 status"]
    #[inline(always)]
    pub const fn conf_status(self) -> CONF_STATUS {
        unsafe { <CONF_STATUS>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0xa4 - sdio_slave redundant control registers"]
    #[inline(always)]
    pub const fn sdio_slave_eco_low(self) -> SDIO_SLAVE_ECO_LOW {
        unsafe { <SDIO_SLAVE_ECO_LOW>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - sdio_slave redundant control registers"]
    #[inline(always)]
    pub const fn sdio_slave_eco_high(self) -> SDIO_SLAVE_ECO_HIGH {
        unsafe { <SDIO_SLAVE_ECO_HIGH>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - sdio_slave redundant control registers"]
    #[inline(always)]
    pub const fn sdio_slave_eco_conf(self) -> SDIO_SLAVE_ECO_CONF {
        unsafe { <SDIO_SLAVE_ECO_CONF>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - sdio slave ldo control register"]
    #[inline(always)]
    pub const fn sdio_slave_ldo_conf(self) -> SDIO_SLAVE_LDO_CONF {
        unsafe { <SDIO_SLAVE_LDO_CONF>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xfc - ******* Description ***********"]
    #[inline(always)]
    pub const fn sdio_date(self) -> SDIO_DATE {
        unsafe { <SDIO_DATE>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
}
#[doc = "Configure sdio cis content\n\nRead-write, reset value `0x0092_6666`. Fields: [`R`](cfg_data0::R), [`W`](cfg_data0::W)."]
pub type CFG_DATA0 = crate::Reg<cfg_data0::CFG_DATA0_SPEC>;
#[doc = "Configure sdio cis content"]
pub mod cfg_data0;
#[doc = "SDIO configuration register\n\nRead-write, reset value `0x0023_2011`. Fields: [`R`](cfg_data1::R), [`W`](cfg_data1::W)."]
pub type CFG_DATA1 = crate::Reg<cfg_data1::CFG_DATA1_SPEC>;
#[doc = "SDIO configuration register"]
pub mod cfg_data1;
#[doc = "Timing configuration registers\n\nRead-write, reset value `0x1578_0812`. Fields: [`R`](cfg_timing::R), [`W`](cfg_timing::W)."]
pub type CFG_TIMING = crate::Reg<cfg_timing::CFG_TIMING_SPEC>;
#[doc = "Timing configuration registers"]
pub mod cfg_timing;
#[doc = "update sdio configurations\n\nWrite-only, reset value `0`. Fields: [`W`](cfg_update::W)."]
pub type CFG_UPDATE = crate::Reg<cfg_update::CFG_UPDATE_SPEC>;
#[doc = "update sdio configurations"]
pub mod cfg_update;
#[doc = "SDIO configuration register\n\nRead-write, reset value `0x2382_0000`. Fields: [`R`](cfg_data7::R), [`W`](cfg_data7::W)."]
pub type CFG_DATA7 = crate::Reg<cfg_data7::CFG_DATA7_SPEC>;
#[doc = "SDIO configuration register"]
pub mod cfg_data7;
#[doc = "SDIO cis configuration register\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](cis_conf_w::R), [`W`](cis_conf_w::W)."]
pub type CIS_CONF_W = crate::Reg<cis_conf_w::CIS_CONF_W_SPEC>;
#[doc = "SDIO cis configuration register"]
pub mod cis_conf_w;
#[doc = "SDIO cis configuration register\n\nRead-write, reset value `0x0092_7777`. Fields: [`R`](cfg_data16::R), [`W`](cfg_data16::W)."]
pub type CFG_DATA16 = crate::Reg<cfg_data16::CFG_DATA16_SPEC>;
#[doc = "SDIO cis configuration register"]
pub mod cfg_data16;
#[doc = "configure int to start and end ahead of time in uhs1 mode\n\nRead-write, reset value `0`. Fields: [`R`](cfg_uhs1_int_mode::R), [`W`](cfg_uhs1_int_mode::W)."]
pub type CFG_UHS1_INT_MODE = crate::Reg<cfg_uhs1_int_mode::CFG_UHS1_INT_MODE_SPEC>;
#[doc = "configure int to start and end ahead of time in uhs1 mode"]
pub mod cfg_uhs1_int_mode;
#[doc = "func0 config0 status\n\nRead-only, reset value `0`. Fields: [`R`](conf_status::R)."]
pub type CONF_STATUS = crate::Reg<conf_status::CONF_STATUS_SPEC>;
#[doc = "func0 config0 status"]
pub mod conf_status;
#[doc = "sdio_slave redundant control registers\n\nRead-write, reset value `0`. Fields: [`R`](sdio_slave_eco_low::R), [`W`](sdio_slave_eco_low::W)."]
pub type SDIO_SLAVE_ECO_LOW = crate::Reg<sdio_slave_eco_low::SDIO_SLAVE_ECO_LOW_SPEC>;
#[doc = "sdio_slave redundant control registers"]
pub mod sdio_slave_eco_low;
#[doc = "sdio_slave redundant control registers\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](sdio_slave_eco_high::R), [`W`](sdio_slave_eco_high::W)."]
pub type SDIO_SLAVE_ECO_HIGH = crate::Reg<sdio_slave_eco_high::SDIO_SLAVE_ECO_HIGH_SPEC>;
#[doc = "sdio_slave redundant control registers"]
pub mod sdio_slave_eco_high;
#[doc = "sdio_slave redundant control registers\n\nRead-write, reset value `0`. Fields: [`R`](sdio_slave_eco_conf::R), [`W`](sdio_slave_eco_conf::W)."]
pub type SDIO_SLAVE_ECO_CONF = crate::Reg<sdio_slave_eco_conf::SDIO_SLAVE_ECO_CONF_SPEC>;
#[doc = "sdio_slave redundant control registers"]
pub mod sdio_slave_eco_conf;
#[doc = "sdio slave ldo control register\n\nRead-write, reset value `0x14`. Fields: [`R`](sdio_slave_ldo_conf::R), [`W`](sdio_slave_ldo_conf::W)."]
pub type SDIO_SLAVE_LDO_CONF = crate::Reg<sdio_slave_ldo_conf::SDIO_SLAVE_LDO_CONF_SPEC>;
#[doc = "sdio slave ldo control register"]
pub mod sdio_slave_ldo_conf;
pub use crate::aes::{date as sdio_date, DATE as SDIO_DATE};
