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
    #[doc = "0x38 - need_des"]
    #[inline(always)]
    pub const fn cfg0(self) -> CFG0 {
        unsafe { <CFG0>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - need_des"]
    #[inline(always)]
    pub const fn cfg1(self) -> CFG1 {
        unsafe { <CFG1>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - need_des"]
    #[inline(always)]
    pub const fn cfg2(self) -> CFG2 {
        unsafe { <CFG2>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x3fc - Configure register."]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "need_des\n\nRead-write, reset value `0x01`. Fields: [`R`](cfg0::R), [`W`](cfg0::W)."]
pub type CFG0 = crate::Reg<cfg0::CFG0_SPEC>;
#[doc = "need_des"]
pub mod cfg0;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](cfg1::R)."]
pub type CFG1 = crate::Reg<cfg1::CFG1_SPEC>;
#[doc = "need_des"]
pub mod cfg1;
#[doc = "need_des\n\nRead-write, reset value `0x80ff`. Fields: [`R`](cfg2::R), [`W`](cfg2::W)."]
pub type CFG2 = crate::Reg<cfg2::CFG2_SPEC>;
#[doc = "need_des"]
pub mod cfg2;
#[doc = "Configure register.\n\nRead-write, reset value `0x0250_2050`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "Configure register."]
pub mod date;
