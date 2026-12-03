#[doc = "Register `GPIO_DED_HOLD_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `GPIO_DED_HOLD_CTRL` writer"]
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
    #[doc = "Bits 0:25 - hold control for gpio63~56"]
    #[inline(always)]
    pub fn reg_gpio_ded_hold(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x03ff_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:25 - hold control for gpio63~56"]
    #[inline(always)]
    pub fn reg_gpio_ded_hold(
        &mut self,
    ) -> crate::FieldWriter<'_, GPIO_DED_HOLD_CTRL_SPEC, 26, u32> {
        <crate::FieldWriter<'_, GPIO_DED_HOLD_CTRL_SPEC, 26, u32>>::new(self, 0)
    }
}
#[doc = "`GPIO_DED_HOLD_CTRL` register"]
pub struct GPIO_DED_HOLD_CTRL_SPEC;
unsafe impl crate::RegisterSpec for GPIO_DED_HOLD_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
