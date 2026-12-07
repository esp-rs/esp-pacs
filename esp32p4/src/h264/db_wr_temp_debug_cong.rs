#[doc = "Register `DB_WR_TEMP_DEBUG_CONG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DB_WR_TEMP_DEBUG_CONG` writer"]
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
    #[doc = "Bit 0 - Configure deblocking fliter whether or not to replace write temp data.\\\\0: not replace\\\\1: replace"]
    #[inline(always)]
    pub fn dbg_replace_wr_db_temp_data_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:24 - Configure deblocking filter write temp data to be replaced.byte0~2 is VUY"]
    #[inline(always)]
    pub fn dbg_replace_wr_db_temp_data(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new((self.bits >> 1) & 0x00ff_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configure deblocking fliter whether or not to replace write temp data.\\\\0: not replace\\\\1: replace"]
    #[inline(always)]
    pub fn dbg_replace_wr_db_temp_data_en(
        &mut self,
    ) -> crate::BitWriter<'_, DB_WR_TEMP_DEBUG_CONG_SPEC> {
        <crate::BitWriter<'_, DB_WR_TEMP_DEBUG_CONG_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:24 - Configure deblocking filter write temp data to be replaced.byte0~2 is VUY"]
    #[inline(always)]
    pub fn dbg_replace_wr_db_temp_data(
        &mut self,
    ) -> crate::FieldWriter<'_, DB_WR_TEMP_DEBUG_CONG_SPEC, 24, u32> {
        <crate::FieldWriter<'_, DB_WR_TEMP_DEBUG_CONG_SPEC, 24, u32>>::new(self, 1)
    }
}
#[doc = "`DB_WR_TEMP_DEBUG_CONG` register"]
pub struct DB_WR_TEMP_DEBUG_CONG_SPEC;
unsafe impl crate::RegisterSpec for DB_WR_TEMP_DEBUG_CONG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
