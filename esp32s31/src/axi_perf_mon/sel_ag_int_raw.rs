#[doc = "Register `SEL_AG_INT_RAW` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SEL_AG_INT_RAW` writer"]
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
    #[doc = "Bit 0 - The raw interrupt status of instantaneous bandwidth test data under limit int"]
    #[inline(always)]
    pub fn sel_ag0_record_cnt_under_limit_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The raw interrupt status of instantaneous bandwidth test data under limit int"]
    #[inline(always)]
    pub fn sel_ag1_record_cnt_under_limit_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - The raw interrupt status of instantaneous bandwidth test data under limit int"]
    #[inline(always)]
    pub fn sel_ag2_record_cnt_under_limit_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - The raw interrupt status of instantaneous bandwidth test data under limit int"]
    #[inline(always)]
    pub fn sel_ag3_record_cnt_under_limit_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - The raw interrupt status of instantaneous bandwidth test data under limit int"]
    #[inline(always)]
    pub fn sel_ag4_record_cnt_under_limit_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - The raw interrupt status of instantaneous bandwidth test data under limit int"]
    #[inline(always)]
    pub fn sel_ag5_record_cnt_under_limit_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - The raw interrupt status of instantaneous bandwidth test data under limit int"]
    #[inline(always)]
    pub fn sel_ag6_record_cnt_under_limit_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - The raw interrupt status of instantaneous bandwidth test data under limit int"]
    #[inline(always)]
    pub fn sel_ag0_record_cnt_under_limit_int_raw(
        &mut self,
    ) -> crate::BitWriter<'_, SEL_AG_INT_RAW_SPEC> {
        <crate::BitWriter<'_, SEL_AG_INT_RAW_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - The raw interrupt status of instantaneous bandwidth test data under limit int"]
    #[inline(always)]
    pub fn sel_ag1_record_cnt_under_limit_int_raw(
        &mut self,
    ) -> crate::BitWriter<'_, SEL_AG_INT_RAW_SPEC> {
        <crate::BitWriter<'_, SEL_AG_INT_RAW_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - The raw interrupt status of instantaneous bandwidth test data under limit int"]
    #[inline(always)]
    pub fn sel_ag2_record_cnt_under_limit_int_raw(
        &mut self,
    ) -> crate::BitWriter<'_, SEL_AG_INT_RAW_SPEC> {
        <crate::BitWriter<'_, SEL_AG_INT_RAW_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - The raw interrupt status of instantaneous bandwidth test data under limit int"]
    #[inline(always)]
    pub fn sel_ag3_record_cnt_under_limit_int_raw(
        &mut self,
    ) -> crate::BitWriter<'_, SEL_AG_INT_RAW_SPEC> {
        <crate::BitWriter<'_, SEL_AG_INT_RAW_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - The raw interrupt status of instantaneous bandwidth test data under limit int"]
    #[inline(always)]
    pub fn sel_ag4_record_cnt_under_limit_int_raw(
        &mut self,
    ) -> crate::BitWriter<'_, SEL_AG_INT_RAW_SPEC> {
        <crate::BitWriter<'_, SEL_AG_INT_RAW_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - The raw interrupt status of instantaneous bandwidth test data under limit int"]
    #[inline(always)]
    pub fn sel_ag5_record_cnt_under_limit_int_raw(
        &mut self,
    ) -> crate::BitWriter<'_, SEL_AG_INT_RAW_SPEC> {
        <crate::BitWriter<'_, SEL_AG_INT_RAW_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - The raw interrupt status of instantaneous bandwidth test data under limit int"]
    #[inline(always)]
    pub fn sel_ag6_record_cnt_under_limit_int_raw(
        &mut self,
    ) -> crate::BitWriter<'_, SEL_AG_INT_RAW_SPEC> {
        <crate::BitWriter<'_, SEL_AG_INT_RAW_SPEC>>::new(self, 6)
    }
}
#[doc = "`SEL_AG_INT_RAW` register"]
pub struct SEL_AG_INT_RAW_SPEC;
unsafe impl crate::RegisterSpec for SEL_AG_INT_RAW_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
