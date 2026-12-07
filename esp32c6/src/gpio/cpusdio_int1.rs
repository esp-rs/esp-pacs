#[doc = "Register `CPUSDIO_INT1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:2 - GPIO CPUSDIO interrupt status register for GPIO32-34"]
    #[inline(always)]
    pub fn sdio_int1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
}
#[doc = "`CPUSDIO_INT1` register"]
pub struct CPUSDIO_INT1_SPEC;
unsafe impl crate::RegisterSpec for CPUSDIO_INT1_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
