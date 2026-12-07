#[doc = "Register `MV_MERGE_CONFIG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MV_MERGE_CONFIG` writer"]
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
    #[doc = "Bits 0:1 - Configure mv merge type.\\\\0: merge p16x16 mv\\\\1: merge min mv\\\\2: merge max mv\\\\3: not valid."]
    #[inline(always)]
    pub fn mv_merge_type(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - Configure mv merge output integer part not zero mv or all part not zero mv.\\\\0: output all part not zero mv\\\\1: output integer part not zero mv."]
    #[inline(always)]
    pub fn int_mv_out_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Configure whether or not to enable video A mv merge.\\\\0: disable\\\\1: enable."]
    #[inline(always)]
    pub fn a_mv_merge_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Configure whether or not to enable video B mv merge.\\\\0: disable\\\\1: enable."]
    #[inline(always)]
    pub fn b_mv_merge_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 5:17 - Represents the valid mb number of mv merge output."]
    #[inline(always)]
    pub fn mb_valid_num(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 5) & 0x1fff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - Configure mv merge type.\\\\0: merge p16x16 mv\\\\1: merge min mv\\\\2: merge max mv\\\\3: not valid."]
    #[inline(always)]
    pub fn mv_merge_type(&mut self) -> crate::FieldWriter<'_, MV_MERGE_CONFIG_SPEC, 2> {
        <crate::FieldWriter<'_, MV_MERGE_CONFIG_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bit 2 - Configure mv merge output integer part not zero mv or all part not zero mv.\\\\0: output all part not zero mv\\\\1: output integer part not zero mv."]
    #[inline(always)]
    pub fn int_mv_out_en(&mut self) -> crate::BitWriter<'_, MV_MERGE_CONFIG_SPEC> {
        <crate::BitWriter<'_, MV_MERGE_CONFIG_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configure whether or not to enable video A mv merge.\\\\0: disable\\\\1: enable."]
    #[inline(always)]
    pub fn a_mv_merge_en(&mut self) -> crate::BitWriter<'_, MV_MERGE_CONFIG_SPEC> {
        <crate::BitWriter<'_, MV_MERGE_CONFIG_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Configure whether or not to enable video B mv merge.\\\\0: disable\\\\1: enable."]
    #[inline(always)]
    pub fn b_mv_merge_en(&mut self) -> crate::BitWriter<'_, MV_MERGE_CONFIG_SPEC> {
        <crate::BitWriter<'_, MV_MERGE_CONFIG_SPEC>>::new(self, 4)
    }
}
#[doc = "`MV_MERGE_CONFIG` register"]
pub struct MV_MERGE_CONFIG_SPEC;
unsafe impl crate::RegisterSpec for MV_MERGE_CONFIG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
