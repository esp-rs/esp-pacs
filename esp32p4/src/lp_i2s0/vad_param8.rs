#[doc = "Register `VAD_PARAM8` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `VAD_PARAM8` writer"]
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
    #[doc = "Bits 0:7 - Noise_std boundary low when updating threshold."]
    #[inline(always)]
    pub fn param_thres_upd_bdl(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Noise_std boundary high when updating threshold."]
    #[inline(always)]
    pub fn param_thres_upd_bdh(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:31 - VAD parameter"]
    #[inline(always)]
    pub fn param_feature_burst(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - Noise_std boundary low when updating threshold."]
    #[inline(always)]
    pub fn param_thres_upd_bdl(&mut self) -> crate::FieldWriter<'_, VAD_PARAM8_SPEC, 8> {
        <crate::FieldWriter<'_, VAD_PARAM8_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - Noise_std boundary high when updating threshold."]
    #[inline(always)]
    pub fn param_thres_upd_bdh(&mut self) -> crate::FieldWriter<'_, VAD_PARAM8_SPEC, 8> {
        <crate::FieldWriter<'_, VAD_PARAM8_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:31 - VAD parameter"]
    #[inline(always)]
    pub fn param_feature_burst(&mut self) -> crate::FieldWriter<'_, VAD_PARAM8_SPEC, 16, u16> {
        <crate::FieldWriter<'_, VAD_PARAM8_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`VAD_PARAM8` register"]
pub struct VAD_PARAM8_SPEC;
unsafe impl crate::RegisterSpec for VAD_PARAM8_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x2000_5040;
}
