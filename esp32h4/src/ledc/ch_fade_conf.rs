#[doc = "Register `CH%s_FADE_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 5 - Configures whether or not to pause duty cycle fading of LEDC ch%s.\\\\0: Invalid. No effect\\\\1: Pause"]
    #[inline(always)]
    pub fn ch_fade_pause(&mut self) -> crate::BitWriter<'_, CH_FADE_CONF_SPEC> {
        <crate::BitWriter<'_, CH_FADE_CONF_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Configures whether or nor to resume duty cycle fading of LEDC ch%s.\\\\0: Invalid. No effect\\\\1: Resume"]
    #[inline(always)]
    pub fn ch_fade_resume(&mut self) -> crate::BitWriter<'_, CH_FADE_CONF_SPEC> {
        <crate::BitWriter<'_, CH_FADE_CONF_SPEC>>::new(self, 6)
    }
}
#[doc = "`CH%s_FADE_CONF` register"]
pub struct CH_FADE_CONF_SPEC;
unsafe impl crate::RegisterSpec for CH_FADE_CONF_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
