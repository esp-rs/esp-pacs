#[doc = "Register `VAD_PARAM4` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `VAD_PARAM4` writer"]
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
    pub fn param_noise_spe_down(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - VAD parameter"]
    #[inline(always)]
    pub fn param_noise_mean_down(&self) -> crate::FieldReader<u16> {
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
    pub fn param_noise_spe_down(&mut self) -> crate::FieldWriter<'_, VAD_PARAM4_SPEC, 16, u16> {
        <crate::FieldWriter<'_, VAD_PARAM4_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:31 - VAD parameter"]
    #[inline(always)]
    pub fn param_noise_mean_down(&mut self) -> crate::FieldWriter<'_, VAD_PARAM4_SPEC, 16, u16> {
        <crate::FieldWriter<'_, VAD_PARAM4_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`VAD_PARAM4` register"]
pub struct VAD_PARAM4_SPEC;
unsafe impl crate::RegisterSpec for VAD_PARAM4_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x799a_6666;
}
