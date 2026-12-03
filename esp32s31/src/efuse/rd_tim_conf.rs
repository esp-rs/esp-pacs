#[doc = "Register `RD_TIM_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RD_TIM_CONF` writer"]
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
    #[doc = "Bits 0:7 - Configures the read hold time (>=14ns). Measurement unit: One cycle of the eFuse core clock."]
    #[inline(always)]
    pub fn thr_a(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Configures the read time (>=52ns). Measurement unit: One cycle of the eFuse core clock."]
    #[inline(always)]
    pub fn trd(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - Configures the read setup time (>=14ns). Measurement unit: One cycle of the eFuse core clock."]
    #[inline(always)]
    pub fn tsur_a(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - Configures the waiting time of reading eFuse memory. Measurement unit: One cycle of the eFuse core clock."]
    #[inline(always)]
    pub fn read_init_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - Configures the read hold time (>=14ns). Measurement unit: One cycle of the eFuse core clock."]
    #[inline(always)]
    pub fn thr_a(&mut self) -> crate::FieldWriter<'_, RD_TIM_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, RD_TIM_CONF_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - Configures the read time (>=52ns). Measurement unit: One cycle of the eFuse core clock."]
    #[inline(always)]
    pub fn trd(&mut self) -> crate::FieldWriter<'_, RD_TIM_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, RD_TIM_CONF_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - Configures the read setup time (>=14ns). Measurement unit: One cycle of the eFuse core clock."]
    #[inline(always)]
    pub fn tsur_a(&mut self) -> crate::FieldWriter<'_, RD_TIM_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, RD_TIM_CONF_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bits 24:31 - Configures the waiting time of reading eFuse memory. Measurement unit: One cycle of the eFuse core clock."]
    #[inline(always)]
    pub fn read_init_num(&mut self) -> crate::FieldWriter<'_, RD_TIM_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, RD_TIM_CONF_SPEC, 8>>::new(self, 24)
    }
}
#[doc = "`RD_TIM_CONF` register"]
pub struct RD_TIM_CONF_SPEC;
unsafe impl crate::RegisterSpec for RD_TIM_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1b01_0201;
}
