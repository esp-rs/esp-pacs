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
    #[doc = "0x00 - I2C RTC Configuration register 2"]
    #[inline(always)]
    pub const fn config2(self) -> CONFIG2 {
        unsafe { <CONFIG2>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x44 - I2C RTC Configuration register 1"]
    #[inline(always)]
    pub const fn config1(self) -> CONFIG1 {
        unsafe { <CONFIG1>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - I2C RTC Configuration register 0"]
    #[inline(always)]
    pub const fn config0(self) -> CONFIG0 {
        unsafe { <CONFIG0>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
}
#[doc = "I2C RTC Configuration register 2\n\nRead-write, reset value `0`. Fields: [`R`](config2::R), [`W`](config2::W)."]
pub type CONFIG2 = crate::Reg<config2::CONFIG2_SPEC>;
#[doc = "I2C RTC Configuration register 2"]
pub mod config2;
#[doc = "I2C RTC Configuration register 1\n\nRead-write, reset value `0`. Fields: [`R`](config1::R), [`W`](config1::W)."]
pub type CONFIG1 = crate::Reg<config1::CONFIG1_SPEC>;
#[doc = "I2C RTC Configuration register 1"]
pub mod config1;
#[doc = "I2C RTC Configuration register 0\n\nRead-write, reset value `0`. Fields: [`R`](config0::R), [`W`](config0::W)."]
pub type CONFIG0 = crate::Reg<config0::CONFIG0_SPEC>;
#[doc = "I2C RTC Configuration register 0"]
pub mod config0;
