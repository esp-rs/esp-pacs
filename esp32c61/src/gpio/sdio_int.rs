#[doc = "Register `SDIO_INT` reader"]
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
    #[doc = "Bits 0:31 - GPIO_SDIO_INT interrupt status register for GPIO0-31"]
    #[inline(always)]
    pub fn sdio_int(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`SDIO_INT` register"]
pub struct SDIO_INT_SPEC;
unsafe impl crate::RegisterSpec for SDIO_INT_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
