#[doc = "Register `VAD_PARAM7` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `VAD_PARAM7` writer"]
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
    #[doc = "Bits 0:15 - VAD parameter"]
    #[inline(always)]
    pub fn param_thres_upd_base(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - VAD parameter"]
    #[inline(always)]
    pub fn param_thres_upd_vary(&self) -> crate::FieldReader<u16> {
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
    #[doc = "Bits 0:15 - VAD parameter"]
    #[inline(always)]
    pub fn param_thres_upd_base(&mut self) -> crate::FieldWriter<'_, VAD_PARAM7_SPEC, 16, u16> {
        <crate::FieldWriter<'_, VAD_PARAM7_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:31 - VAD parameter"]
    #[inline(always)]
    pub fn param_thres_upd_vary(&mut self) -> crate::FieldWriter<'_, VAD_PARAM7_SPEC, 16, u16> {
        <crate::FieldWriter<'_, VAD_PARAM7_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`VAD_PARAM7` register"]
pub struct VAD_PARAM7_SPEC;
unsafe impl crate::RegisterSpec for VAD_PARAM7_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0148_7eb8;
}
