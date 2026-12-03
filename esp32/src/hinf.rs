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
    #[doc = "0x00 - "]
    #[inline(always)]
    pub const fn cfg_data0(self) -> CFG_DATA0 {
        unsafe { <CFG_DATA0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - "]
    #[inline(always)]
    pub const fn cfg_data1(self) -> CFG_DATA1 {
        unsafe { <CFG_DATA1>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x1c - "]
    #[inline(always)]
    pub const fn cfg_data7(self) -> CFG_DATA7 {
        unsafe { <CFG_DATA7>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - "]
    #[inline(always)]
    pub const fn cis_conf0(self) -> CIS_CONF0 {
        unsafe { <CIS_CONF0>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - "]
    #[inline(always)]
    pub const fn cis_conf1(self) -> CIS_CONF1 {
        unsafe { <CIS_CONF1>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - "]
    #[inline(always)]
    pub const fn cis_conf2(self) -> CIS_CONF2 {
        unsafe { <CIS_CONF2>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - "]
    #[inline(always)]
    pub const fn cis_conf3(self) -> CIS_CONF3 {
        unsafe { <CIS_CONF3>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - "]
    #[inline(always)]
    pub const fn cis_conf4(self) -> CIS_CONF4 {
        unsafe { <CIS_CONF4>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - "]
    #[inline(always)]
    pub const fn cis_conf5(self) -> CIS_CONF5 {
        unsafe { <CIS_CONF5>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - "]
    #[inline(always)]
    pub const fn cis_conf6(self) -> CIS_CONF6 {
        unsafe { <CIS_CONF6>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - "]
    #[inline(always)]
    pub const fn cis_conf7(self) -> CIS_CONF7 {
        unsafe { <CIS_CONF7>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - "]
    #[inline(always)]
    pub const fn cfg_data16(self) -> CFG_DATA16 {
        unsafe { <CFG_DATA16>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0xfc - "]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
}
#[doc = "Read-write, reset value `0x2222_6666`. Fields: [`R`](cfg_data0::R), [`W`](cfg_data0::W)."]
pub type CFG_DATA0 = crate::Reg<cfg_data0::CFG_DATA0_SPEC>;
#[doc = ""]
pub mod cfg_data0;
#[doc = "Read-write, reset value `0x0111_0011`. Fields: [`R`](cfg_data1::R), [`W`](cfg_data1::W)."]
pub type CFG_DATA1 = crate::Reg<cfg_data1::CFG_DATA1_SPEC>;
#[doc = ""]
pub mod cfg_data1;
#[doc = "Read-write, reset value `0x0002_0000`. Fields: [`R`](cfg_data7::R), [`W`](cfg_data7::W)."]
pub type CFG_DATA7 = crate::Reg<cfg_data7::CFG_DATA7_SPEC>;
#[doc = ""]
pub mod cfg_data7;
#[doc = "Read-write, reset value `0xffff_ffff`. Fields: [`R`](cis_conf0::R), [`W`](cis_conf0::W)."]
pub type CIS_CONF0 = crate::Reg<cis_conf0::CIS_CONF0_SPEC>;
#[doc = ""]
pub mod cis_conf0;
#[doc = "Read-write, reset value `0xffff_ffff`. Fields: [`R`](cis_conf1::R), [`W`](cis_conf1::W)."]
pub type CIS_CONF1 = crate::Reg<cis_conf1::CIS_CONF1_SPEC>;
#[doc = ""]
pub mod cis_conf1;
#[doc = "Read-write, reset value `0xffff_ffff`. Fields: [`R`](cis_conf2::R), [`W`](cis_conf2::W)."]
pub type CIS_CONF2 = crate::Reg<cis_conf2::CIS_CONF2_SPEC>;
#[doc = ""]
pub mod cis_conf2;
#[doc = "Read-write, reset value `0xffff_ffff`. Fields: [`R`](cis_conf3::R), [`W`](cis_conf3::W)."]
pub type CIS_CONF3 = crate::Reg<cis_conf3::CIS_CONF3_SPEC>;
#[doc = ""]
pub mod cis_conf3;
#[doc = "Read-write, reset value `0xffff_ffff`. Fields: [`R`](cis_conf4::R), [`W`](cis_conf4::W)."]
pub type CIS_CONF4 = crate::Reg<cis_conf4::CIS_CONF4_SPEC>;
#[doc = ""]
pub mod cis_conf4;
#[doc = "Read-write, reset value `0xffff_ffff`. Fields: [`R`](cis_conf5::R), [`W`](cis_conf5::W)."]
pub type CIS_CONF5 = crate::Reg<cis_conf5::CIS_CONF5_SPEC>;
#[doc = ""]
pub mod cis_conf5;
#[doc = "Read-write, reset value `0xffff_ffff`. Fields: [`R`](cis_conf6::R), [`W`](cis_conf6::W)."]
pub type CIS_CONF6 = crate::Reg<cis_conf6::CIS_CONF6_SPEC>;
#[doc = ""]
pub mod cis_conf6;
#[doc = "Read-write, reset value `0xffff_ffff`. Fields: [`R`](cis_conf7::R), [`W`](cis_conf7::W)."]
pub type CIS_CONF7 = crate::Reg<cis_conf7::CIS_CONF7_SPEC>;
#[doc = ""]
pub mod cis_conf7;
#[doc = "Read-write, reset value `0x3333_6666`. Fields: [`R`](cfg_data16::R), [`W`](cfg_data16::W)."]
pub type CFG_DATA16 = crate::Reg<cfg_data16::CFG_DATA16_SPEC>;
#[doc = ""]
pub mod cfg_data16;
pub use crate::apb_ctrl::{date, DATE};
