#[doc = "Register `VAD_PARAM0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `VAD_PARAM0` writer"]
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
    pub fn param_min_energy(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:24 - VAD parameter"]
    #[inline(always)]
    pub fn param_init_frame_num(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0x01ff) as u16)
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
    pub fn param_min_energy(&mut self) -> crate::FieldWriter<'_, VAD_PARAM0_SPEC, 16, u16> {
        <crate::FieldWriter<'_, VAD_PARAM0_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:24 - VAD parameter"]
    #[inline(always)]
    pub fn param_init_frame_num(&mut self) -> crate::FieldWriter<'_, VAD_PARAM0_SPEC, 9, u16> {
        <crate::FieldWriter<'_, VAD_PARAM0_SPEC, 9, u16>>::new(self, 16)
    }
}
#[doc = "`VAD_PARAM0` register"]
pub struct VAD_PARAM0_SPEC;
unsafe impl crate::RegisterSpec for VAD_PARAM0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x00c8_1388;
}
