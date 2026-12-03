#[doc = "Register `DSC_PARAMETER` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DSC_PARAMETER` writer"]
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
    #[doc = "Bit 0 - NA"]
    #[inline(always)]
    pub fn compression_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 8:9 - NA"]
    #[inline(always)]
    pub fn compress_algo(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 16:17 - NA"]
    #[inline(always)]
    pub fn pps_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - NA"]
    #[inline(always)]
    pub fn compression_mode(&mut self) -> crate::BitWriter<'_, DSC_PARAMETER_SPEC> {
        <crate::BitWriter<'_, DSC_PARAMETER_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 8:9 - NA"]
    #[inline(always)]
    pub fn compress_algo(&mut self) -> crate::FieldWriter<'_, DSC_PARAMETER_SPEC, 2> {
        <crate::FieldWriter<'_, DSC_PARAMETER_SPEC, 2>>::new(self, 8)
    }
    #[doc = "Bits 16:17 - NA"]
    #[inline(always)]
    pub fn pps_sel(&mut self) -> crate::FieldWriter<'_, DSC_PARAMETER_SPEC, 2> {
        <crate::FieldWriter<'_, DSC_PARAMETER_SPEC, 2>>::new(self, 16)
    }
}
#[doc = "`DSC_PARAMETER` register"]
pub struct DSC_PARAMETER_SPEC;
unsafe impl crate::RegisterSpec for DSC_PARAMETER_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
