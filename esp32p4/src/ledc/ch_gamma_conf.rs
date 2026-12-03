#[doc = "Register `CH%s_GAMMA_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CH%s_GAMMA_CONF` writer"]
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
    #[doc = "Bits 0:4 - Configures the number of duty cycle fading rages for LEDC ch%s."]
    #[inline(always)]
    pub fn ch_gamma_entry_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:4 - Configures the number of duty cycle fading rages for LEDC ch%s."]
    #[inline(always)]
    pub fn ch_gamma_entry_num(&mut self) -> crate::FieldWriter<'_, CH_GAMMA_CONF_SPEC, 5> {
        <crate::FieldWriter<'_, CH_GAMMA_CONF_SPEC, 5>>::new(self, 0)
    }
    #[doc = "Bit 5 - Configures whether or not to pause duty cycle fading of LEDC ch%s.\\\\0: Invalid. No effect\\\\1: Pause"]
    #[inline(always)]
    pub fn ch_gamma_pause(&mut self) -> crate::BitWriter<'_, CH_GAMMA_CONF_SPEC> {
        <crate::BitWriter<'_, CH_GAMMA_CONF_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Configures whether or nor to resume duty cycle fading of LEDC ch%s.\\\\0: Invalid. No effect\\\\1: Resume"]
    #[inline(always)]
    pub fn ch_gamma_resume(&mut self) -> crate::BitWriter<'_, CH_GAMMA_CONF_SPEC> {
        <crate::BitWriter<'_, CH_GAMMA_CONF_SPEC>>::new(self, 6)
    }
}
#[doc = "`CH%s_GAMMA_CONF` register"]
pub struct CH_GAMMA_CONF_SPEC;
unsafe impl crate::RegisterSpec for CH_GAMMA_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
