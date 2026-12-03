#[doc = "Register `CACHE_L2_CACHE_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CACHE_L2_CACHE_CTRL` writer"]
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
    #[doc = "Bit 4 - The bit is used to disable DMA access L2-Cache, 0: enable, 1: disable"]
    #[inline(always)]
    pub fn cache_l2_cache_shut_dma(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 8:15 - Reserved"]
    #[inline(always)]
    pub fn cache_l2_cache_undef_op(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 8:15 - Reserved"]
    #[inline(always)]
    pub fn cache_l2_cache_undef_op(
        &mut self,
    ) -> crate::FieldWriter<'_, CACHE_L2_CACHE_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, CACHE_L2_CACHE_CTRL_SPEC, 8>>::new(self, 8)
    }
}
#[doc = "`CACHE_L2_CACHE_CTRL` register"]
pub struct CACHE_L2_CACHE_CTRL_SPEC;
unsafe impl crate::RegisterSpec for CACHE_L2_CACHE_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
