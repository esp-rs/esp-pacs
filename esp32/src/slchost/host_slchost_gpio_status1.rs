#[doc = "Register `HOST_SLCHOST_GPIO_STATUS1` reader"]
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
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn host_gpio_sdio_int1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
}
#[doc = "`HOST_SLCHOST_GPIO_STATUS1` register"]
pub struct HOST_SLCHOST_GPIO_STATUS1_SPEC;
unsafe impl crate::RegisterSpec for HOST_SLCHOST_GPIO_STATUS1_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
