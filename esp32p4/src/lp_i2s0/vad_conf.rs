#[doc = "Register `VAD_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `VAD_CONF` writer"]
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
    #[doc = "Bit 0 - VAD enable register"]
    #[inline(always)]
    pub fn vad_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - VAD enable register"]
    #[inline(always)]
    pub fn vad_en(&mut self) -> crate::BitWriter<'_, VAD_CONF_SPEC> {
        <crate::BitWriter<'_, VAD_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - VAD reset register"]
    #[inline(always)]
    pub fn vad_reset(&mut self) -> crate::BitWriter<'_, VAD_CONF_SPEC> {
        <crate::BitWriter<'_, VAD_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - VAD force start register."]
    #[inline(always)]
    pub fn vad_force_start(&mut self) -> crate::BitWriter<'_, VAD_CONF_SPEC> {
        <crate::BitWriter<'_, VAD_CONF_SPEC>>::new(self, 2)
    }
}
#[doc = "`VAD_CONF` register"]
pub struct VAD_CONF_SPEC;
unsafe impl crate::RegisterSpec for VAD_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
