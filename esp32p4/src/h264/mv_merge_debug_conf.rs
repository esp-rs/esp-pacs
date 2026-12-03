#[doc = "Register `MV_MERGE_DEBUG_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MV_MERGE_DEBUG_CONF` writer"]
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
    #[doc = "Bit 0 - Configures whether to replace mv merge data.\\\\0: not replace\\\\1: replace"]
    #[inline(always)]
    pub fn dbg_replace_mv_merge_data_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:8 - Configures mv merge data to be replaced."]
    #[inline(always)]
    pub fn dbg_replace_mv_merge_data(&self) -> crate::FieldReader {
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
    #[doc = "Bit 0 - Configures whether to replace mv merge data.\\\\0: not replace\\\\1: replace"]
    #[inline(always)]
    pub fn dbg_replace_mv_merge_data_en(
        &mut self,
    ) -> crate::BitWriter<'_, MV_MERGE_DEBUG_CONF_SPEC> {
        <crate::BitWriter<'_, MV_MERGE_DEBUG_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:8 - Configures mv merge data to be replaced."]
    #[inline(always)]
    pub fn dbg_replace_mv_merge_data(
        &mut self,
    ) -> crate::FieldWriter<'_, MV_MERGE_DEBUG_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, MV_MERGE_DEBUG_CONF_SPEC, 8>>::new(self, 1)
    }
}
#[doc = "`MV_MERGE_DEBUG_CONF` register"]
pub struct MV_MERGE_DEBUG_CONF_SPEC;
unsafe impl crate::RegisterSpec for MV_MERGE_DEBUG_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
