#[doc = "Register `VAD_PARAM6` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `VAD_PARAM6` writer"]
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
    #[doc = "Bits 0:15 - Feature_sum threshold to determine noise_std max value when vad_tag=1, equal to ((noise_std_max)>>11)^2*5"]
    #[inline(always)]
    pub fn param_noise_std_fs_thsl(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Feature_sum threshold to determine noise_std max value when vad_tag=0, equal to ((noise_std_max)>>11)^2*5"]
    #[inline(always)]
    pub fn param_noise_std_fs_thsh(&self) -> crate::FieldReader<u16> {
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
    #[doc = "Bits 0:15 - Feature_sum threshold to determine noise_std max value when vad_tag=1, equal to ((noise_std_max)>>11)^2*5"]
    #[inline(always)]
    pub fn param_noise_std_fs_thsl(&mut self) -> crate::FieldWriter<'_, VAD_PARAM6_SPEC, 16, u16> {
        <crate::FieldWriter<'_, VAD_PARAM6_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:31 - Feature_sum threshold to determine noise_std max value when vad_tag=0, equal to ((noise_std_max)>>11)^2*5"]
    #[inline(always)]
    pub fn param_noise_std_fs_thsh(&mut self) -> crate::FieldWriter<'_, VAD_PARAM6_SPEC, 16, u16> {
        <crate::FieldWriter<'_, VAD_PARAM6_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`VAD_PARAM6` register"]
pub struct VAD_PARAM6_SPEC;
unsafe impl crate::RegisterSpec for VAD_PARAM6_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xb400_7d00;
}
