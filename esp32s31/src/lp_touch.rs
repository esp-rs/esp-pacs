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
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - need_des"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - need_des"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - need_des"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - need_des"]
    #[inline(always)]
    pub const fn chn_status(self) -> CHN_STATUS {
        unsafe { <CHN_STATUS>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - need_des"]
    #[inline(always)]
    pub const fn status_0(self) -> STATUS_0 {
        unsafe { <STATUS_0>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - need_des"]
    #[inline(always)]
    pub const fn status_1(self) -> STATUS_1 {
        unsafe { <STATUS_1>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - need_des"]
    #[inline(always)]
    pub const fn status_2(self) -> STATUS_2 {
        unsafe { <STATUS_2>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - need_des"]
    #[inline(always)]
    pub const fn status_3(self) -> STATUS_3 {
        unsafe { <STATUS_3>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - need_des"]
    #[inline(always)]
    pub const fn status_4(self) -> STATUS_4 {
        unsafe { <STATUS_4>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - need_des"]
    #[inline(always)]
    pub const fn status_5(self) -> STATUS_5 {
        unsafe { <STATUS_5>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - need_des"]
    #[inline(always)]
    pub const fn status_6(self) -> STATUS_6 {
        unsafe { <STATUS_6>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - need_des"]
    #[inline(always)]
    pub const fn status_7(self) -> STATUS_7 {
        unsafe { <STATUS_7>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - need_des"]
    #[inline(always)]
    pub const fn status_8(self) -> STATUS_8 {
        unsafe { <STATUS_8>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - need_des"]
    #[inline(always)]
    pub const fn status_9(self) -> STATUS_9 {
        unsafe { <STATUS_9>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - need_des"]
    #[inline(always)]
    pub const fn status_10(self) -> STATUS_10 {
        unsafe { <STATUS_10>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - need_des"]
    #[inline(always)]
    pub const fn status_11(self) -> STATUS_11 {
        unsafe { <STATUS_11>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - need_des"]
    #[inline(always)]
    pub const fn status_12(self) -> STATUS_12 {
        unsafe { <STATUS_12>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - need_des"]
    #[inline(always)]
    pub const fn status_13(self) -> STATUS_13 {
        unsafe { <STATUS_13>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - need_des"]
    #[inline(always)]
    pub const fn status_14(self) -> STATUS_14 {
        unsafe { <STATUS_14>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - need_des"]
    #[inline(always)]
    pub const fn status_15(self) -> STATUS_15 {
        unsafe { <STATUS_15>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - need_des"]
    #[inline(always)]
    pub const fn status_16(self) -> STATUS_16 {
        unsafe { <STATUS_16>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - need_des"]
    #[inline(always)]
    pub const fn status_17(self) -> STATUS_17 {
        unsafe { <STATUS_17>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - need_des"]
    #[inline(always)]
    pub const fn chn_tmp_status(self) -> CHN_TMP_STATUS {
        unsafe { <CHN_TMP_STATUS>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x100 - need_des"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
}
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "need_des"]
pub mod int_raw;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "need_des"]
pub mod int_st;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "need_des"]
pub mod int_ena;
#[doc = "need_des\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "need_des"]
pub mod int_clr;
#[doc = "need_des\n\nRead-only, reset value `0x000f_0000`. Fields: [`R`](chn_status::R)."]
pub type CHN_STATUS = crate::Reg<chn_status::CHN_STATUS_SPEC>;
#[doc = "need_des"]
pub mod chn_status;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](status_0::R)."]
pub type STATUS_0 = crate::Reg<status_0::STATUS_0_SPEC>;
#[doc = "need_des"]
pub mod status_0;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](status_1::R)."]
pub type STATUS_1 = crate::Reg<status_1::STATUS_1_SPEC>;
#[doc = "need_des"]
pub mod status_1;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](status_2::R)."]
pub type STATUS_2 = crate::Reg<status_2::STATUS_2_SPEC>;
#[doc = "need_des"]
pub mod status_2;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](status_3::R)."]
pub type STATUS_3 = crate::Reg<status_3::STATUS_3_SPEC>;
#[doc = "need_des"]
pub mod status_3;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](status_4::R)."]
pub type STATUS_4 = crate::Reg<status_4::STATUS_4_SPEC>;
#[doc = "need_des"]
pub mod status_4;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](status_5::R)."]
pub type STATUS_5 = crate::Reg<status_5::STATUS_5_SPEC>;
#[doc = "need_des"]
pub mod status_5;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](status_6::R)."]
pub type STATUS_6 = crate::Reg<status_6::STATUS_6_SPEC>;
#[doc = "need_des"]
pub mod status_6;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](status_7::R)."]
pub type STATUS_7 = crate::Reg<status_7::STATUS_7_SPEC>;
#[doc = "need_des"]
pub mod status_7;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](status_8::R)."]
pub type STATUS_8 = crate::Reg<status_8::STATUS_8_SPEC>;
#[doc = "need_des"]
pub mod status_8;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](status_9::R)."]
pub type STATUS_9 = crate::Reg<status_9::STATUS_9_SPEC>;
#[doc = "need_des"]
pub mod status_9;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](status_10::R)."]
pub type STATUS_10 = crate::Reg<status_10::STATUS_10_SPEC>;
#[doc = "need_des"]
pub mod status_10;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](status_11::R)."]
pub type STATUS_11 = crate::Reg<status_11::STATUS_11_SPEC>;
#[doc = "need_des"]
pub mod status_11;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](status_12::R)."]
pub type STATUS_12 = crate::Reg<status_12::STATUS_12_SPEC>;
#[doc = "need_des"]
pub mod status_12;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](status_13::R)."]
pub type STATUS_13 = crate::Reg<status_13::STATUS_13_SPEC>;
#[doc = "need_des"]
pub mod status_13;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](status_14::R)."]
pub type STATUS_14 = crate::Reg<status_14::STATUS_14_SPEC>;
#[doc = "need_des"]
pub mod status_14;
#[doc = "need_des\n\nRead-only, reset value `0xffff`. Fields: [`R`](status_15::R)."]
pub type STATUS_15 = crate::Reg<status_15::STATUS_15_SPEC>;
#[doc = "need_des"]
pub mod status_15;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](status_16::R)."]
pub type STATUS_16 = crate::Reg<status_16::STATUS_16_SPEC>;
#[doc = "need_des"]
pub mod status_16;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](status_17::R)."]
pub type STATUS_17 = crate::Reg<status_17::STATUS_17_SPEC>;
#[doc = "need_des"]
pub mod status_17;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](chn_tmp_status::R)."]
pub type CHN_TMP_STATUS = crate::Reg<chn_tmp_status::CHN_TMP_STATUS_SPEC>;
#[doc = "need_des"]
pub mod chn_tmp_status;
#[doc = "need_des\n\nRead-write, reset value `0x0250_4070`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "need_des"]
pub mod date;
