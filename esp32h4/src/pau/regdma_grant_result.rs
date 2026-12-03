#[doc = "Register `REGDMA_GRANT_RESULT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `REGDMA_GRANT_RESULT` writer"]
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
    #[doc = "Bits 0:6 - Grant start result"]
    #[inline(always)]
    pub fn grant_start_result(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bits 7:13 - Grant done result"]
    #[inline(always)]
    pub fn grant_done_result(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 0x7f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 14 - Grant result clear"]
    #[inline(always)]
    pub fn grant_result_clr(&mut self) -> crate::BitWriter<'_, REGDMA_GRANT_RESULT_SPEC> {
        <crate::BitWriter<'_, REGDMA_GRANT_RESULT_SPEC>>::new(self, 14)
    }
}
#[doc = "`REGDMA_GRANT_RESULT` register"]
pub struct REGDMA_GRANT_RESULT_SPEC;
unsafe impl crate::RegisterSpec for REGDMA_GRANT_RESULT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
