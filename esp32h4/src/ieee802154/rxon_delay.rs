#[doc = "Register `RXON_DELAY` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RXON_DELAY` writer"]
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
    #[doc = "Bits 0:10"]
    #[inline(always)]
    pub fn rxon_delay(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x07ff) as u16)
    }
    #[doc = "Bits 11:21"]
    #[inline(always)]
    pub fn rxon_delay_multi_ch(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 11) & 0x07ff) as u16)
    }
    #[doc = "Bits 22:31"]
    #[inline(always)]
    pub fn rxon_delay_fast_freqhop(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 22) & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:10"]
    #[inline(always)]
    pub fn rxon_delay(&mut self) -> crate::FieldWriter<'_, RXON_DELAY_SPEC, 11, u16> {
        <crate::FieldWriter<'_, RXON_DELAY_SPEC, 11, u16>>::new(self, 0)
    }
    #[doc = "Bits 11:21"]
    #[inline(always)]
    pub fn rxon_delay_multi_ch(&mut self) -> crate::FieldWriter<'_, RXON_DELAY_SPEC, 11, u16> {
        <crate::FieldWriter<'_, RXON_DELAY_SPEC, 11, u16>>::new(self, 11)
    }
    #[doc = "Bits 22:31"]
    #[inline(always)]
    pub fn rxon_delay_fast_freqhop(&mut self) -> crate::FieldWriter<'_, RXON_DELAY_SPEC, 10, u16> {
        <crate::FieldWriter<'_, RXON_DELAY_SPEC, 10, u16>>::new(self, 22)
    }
}
#[doc = "`RXON_DELAY` register"]
pub struct RXON_DELAY_SPEC;
unsafe impl crate::RegisterSpec for RXON_DELAY_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
