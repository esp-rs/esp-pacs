#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Cluster UNIT%s, containing U?_CONF0, U?_CONF1, U?_CONF2, U?_CONF3"]
pub struct UNIT {
    ptr: *mut u8,
}
unsafe impl Send for UNIT {}
unsafe impl crate::FromPtr for UNIT {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl UNIT {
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
    #[doc = "0x00 - Configuration register 0 for unit"]
    #[inline(always)]
    pub const fn conf0(self) -> CONF0 {
        unsafe { <CONF0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Configuration register 1 for unit 0"]
    #[inline(always)]
    pub const fn conf1(self) -> CONF1 {
        unsafe { <CONF1>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Configuration register 2 for unit 0"]
    #[inline(always)]
    pub const fn conf2(self) -> CONF2 {
        unsafe { <CONF2>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Configuration register for unit $n's step value."]
    #[inline(always)]
    pub const fn conf3(self) -> CONF3 {
        unsafe { <CONF3>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
}
#[doc = "Configuration register 0 for unit\n\nRead-write, reset value `0x3c10`. Fields: [`R`](conf0::R), [`W`](conf0::W)."]
pub type CONF0 = crate::Reg<conf0::CONF0_SPEC>;
#[doc = "Configuration register 0 for unit"]
pub mod conf0;
#[doc = "Configuration register 1 for unit 0\n\nRead-write, reset value `0`. Fields: [`R`](conf1::R), [`W`](conf1::W)."]
pub type CONF1 = crate::Reg<conf1::CONF1_SPEC>;
#[doc = "Configuration register 1 for unit 0"]
pub mod conf1;
#[doc = "Configuration register 2 for unit 0\n\nRead-write, reset value `0`. Fields: [`R`](conf2::R), [`W`](conf2::W)."]
pub type CONF2 = crate::Reg<conf2::CONF2_SPEC>;
#[doc = "Configuration register 2 for unit 0"]
pub mod conf2;
#[doc = "Configuration register for unit $n's step value.\n\nRead-write, reset value `0`. Fields: [`R`](conf3::R), [`W`](conf3::W)."]
pub type CONF3 = crate::Reg<conf3::CONF3_SPEC>;
#[doc = "Configuration register for unit $n's step value."]
pub mod conf3;
