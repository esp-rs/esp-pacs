#[doc = "Register `HP_GPIO_SECURITY_1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HP_GPIO_SECURITY_1` writer"]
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
    #[doc = "Bits 0:31 - This field decides whether hp_gpio_config of PIN0~31 can be locked, or not. 0 (default): unlocked. 1: locked."]
    #[inline(always)]
    pub fn hp_gpio_lock_p1(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:31 - This field decides whether hp_gpio_config of PIN0~31 can be locked, or not. 0 (default): unlocked. 1: locked."]
    #[inline(always)]
    pub fn hp_gpio_lock_p1(&mut self) -> crate::FieldWriter<'_, HP_GPIO_SECURITY_1_SPEC, 32, u32> {
        <crate::FieldWriter<'_, HP_GPIO_SECURITY_1_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`HP_GPIO_SECURITY_1` register"]
pub struct HP_GPIO_SECURITY_1_SPEC;
unsafe impl crate::RegisterSpec for HP_GPIO_SECURITY_1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
