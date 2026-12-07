#[doc = "Register `BLETIMGENCNTL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BLETIMGENCNTL` writer"]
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
    #[doc = "Bits 0:8 - Exchange Table prefetch instant (us)"]
    #[inline(always)]
    pub fn prefetch_time(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bits 16:25 - Pre-Fetch abort instant (us)"]
    #[inline(always)]
    pub fn prefetchabort_time(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0x03ff) as u16)
    }
    #[doc = "Bit 31 - Enable Anticipated Pre-Fetch Abort mechanism"]
    #[inline(always)]
    pub fn apfm_en(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:8 - Exchange Table prefetch instant (us)"]
    #[inline(always)]
    pub fn prefetch_time(&mut self) -> crate::FieldWriter<'_, BLETIMGENCNTL_SPEC, 9, u16> {
        <crate::FieldWriter<'_, BLETIMGENCNTL_SPEC, 9, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:25 - Pre-Fetch abort instant (us)"]
    #[inline(always)]
    pub fn prefetchabort_time(&mut self) -> crate::FieldWriter<'_, BLETIMGENCNTL_SPEC, 10, u16> {
        <crate::FieldWriter<'_, BLETIMGENCNTL_SPEC, 10, u16>>::new(self, 16)
    }
    #[doc = "Bit 31 - Enable Anticipated Pre-Fetch Abort mechanism"]
    #[inline(always)]
    pub fn apfm_en(&mut self) -> crate::BitWriter<'_, BLETIMGENCNTL_SPEC> {
        <crate::BitWriter<'_, BLETIMGENCNTL_SPEC>>::new(self, 31)
    }
}
#[doc = "`BLETIMGENCNTL` register"]
pub struct BLETIMGENCNTL_SPEC;
unsafe impl crate::RegisterSpec for BLETIMGENCNTL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
