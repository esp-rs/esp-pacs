#[doc = "Register `LP_GPIO_SECURITY` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LP_GPIO_SECURITY` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:5 - This field decides whether lp_gpio_config can be locked, or not. 0 (default): unlocked. 1: locked."]
    #[inline(always)]
    pub fn lp_gpio_lock(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:5 - This field decides whether lp_gpio_config can be locked, or not. 0 (default): unlocked. 1: locked."]
    #[inline(always)]
    pub fn lp_gpio_lock(&mut self) -> crate::FieldWriter<'_, LP_GPIO_SECURITY_SPEC, 6> {
        <crate::FieldWriter<'_, LP_GPIO_SECURITY_SPEC, 6>>::new(self, 0)
    }
}
#[doc = "`LP_GPIO_SECURITY` register"]
pub struct LP_GPIO_SECURITY_SPEC;
unsafe impl crate::RegisterSpec for LP_GPIO_SECURITY_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
