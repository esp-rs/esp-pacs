#[doc = "Register `BS_DEBUG_CONG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BS_DEBUG_CONG` writer"]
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
    #[doc = "Bit 0 - Configures whether or not to replace bs data.\\\\0: not replace\\\\1: replace"]
    #[inline(always)]
    pub fn dbg_replace_wr_bs_data_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:8 - Configures bs data to be replaced"]
    #[inline(always)]
    pub fn dbg_replace_wr_bs_data(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether or not to replace bs data.\\\\0: not replace\\\\1: replace"]
    #[inline(always)]
    pub fn dbg_replace_wr_bs_data_en(&mut self) -> crate::BitWriter<'_, BS_DEBUG_CONG_SPEC> {
        <crate::BitWriter<'_, BS_DEBUG_CONG_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:8 - Configures bs data to be replaced"]
    #[inline(always)]
    pub fn dbg_replace_wr_bs_data(&mut self) -> crate::FieldWriter<'_, BS_DEBUG_CONG_SPEC, 8> {
        <crate::FieldWriter<'_, BS_DEBUG_CONG_SPEC, 8>>::new(self, 1)
    }
}
#[doc = "`BS_DEBUG_CONG` register"]
pub struct BS_DEBUG_CONG_SPEC;
unsafe impl crate::RegisterSpec for BS_DEBUG_CONG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
