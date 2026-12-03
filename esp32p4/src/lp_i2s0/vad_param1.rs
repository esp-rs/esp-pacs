#[doc = "Register `VAD_PARAM1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `VAD_PARAM1` writer"]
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
    #[doc = "Bits 0:3 - VAD parameter"]
    #[inline(always)]
    pub fn param_min_speech_count(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:10 - VAD parameter"]
    #[inline(always)]
    pub fn param_max_speech_count(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x7f) as u8)
    }
    #[doc = "Bits 11:15 - VAD parameter"]
    #[inline(always)]
    pub fn param_hangover_speech(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 11) & 0x1f) as u8)
    }
    #[doc = "Bits 16:23 - VAD parameter"]
    #[inline(always)]
    pub fn param_hangover_silent(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:30 - VAD parameter"]
    #[inline(always)]
    pub fn param_max_offset(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0x7f) as u8)
    }
    #[doc = "Bit 31 - Set 1 to skip band energy check."]
    #[inline(always)]
    pub fn param_skip_band_energy(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - VAD parameter"]
    #[inline(always)]
    pub fn param_min_speech_count(&mut self) -> crate::FieldWriter<'_, VAD_PARAM1_SPEC, 4> {
        <crate::FieldWriter<'_, VAD_PARAM1_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:10 - VAD parameter"]
    #[inline(always)]
    pub fn param_max_speech_count(&mut self) -> crate::FieldWriter<'_, VAD_PARAM1_SPEC, 7> {
        <crate::FieldWriter<'_, VAD_PARAM1_SPEC, 7>>::new(self, 4)
    }
    #[doc = "Bits 11:15 - VAD parameter"]
    #[inline(always)]
    pub fn param_hangover_speech(&mut self) -> crate::FieldWriter<'_, VAD_PARAM1_SPEC, 5> {
        <crate::FieldWriter<'_, VAD_PARAM1_SPEC, 5>>::new(self, 11)
    }
    #[doc = "Bits 16:23 - VAD parameter"]
    #[inline(always)]
    pub fn param_hangover_silent(&mut self) -> crate::FieldWriter<'_, VAD_PARAM1_SPEC, 8> {
        <crate::FieldWriter<'_, VAD_PARAM1_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bits 24:30 - VAD parameter"]
    #[inline(always)]
    pub fn param_max_offset(&mut self) -> crate::FieldWriter<'_, VAD_PARAM1_SPEC, 7> {
        <crate::FieldWriter<'_, VAD_PARAM1_SPEC, 7>>::new(self, 24)
    }
    #[doc = "Bit 31 - Set 1 to skip band energy check."]
    #[inline(always)]
    pub fn param_skip_band_energy(&mut self) -> crate::BitWriter<'_, VAD_PARAM1_SPEC> {
        <crate::BitWriter<'_, VAD_PARAM1_SPEC>>::new(self, 31)
    }
}
#[doc = "`VAD_PARAM1` register"]
pub struct VAD_PARAM1_SPEC;
unsafe impl crate::RegisterSpec for VAD_PARAM1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x281e_1e43;
}
