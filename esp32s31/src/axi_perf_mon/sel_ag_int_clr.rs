#[doc = "Register `SEL_AG_INT_CLR` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Write 1 to clear instantaneous bandwidth test data under limit int"]
    #[inline(always)]
    pub fn sel_ag0_record_cnt_under_limit_int_clr(
        &mut self,
    ) -> crate::BitWriter<'_, SEL_AG_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SEL_AG_INT_CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Write 1 to clear instantaneous bandwidth test data under limit int"]
    #[inline(always)]
    pub fn sel_ag1_record_cnt_under_limit_int_clr(
        &mut self,
    ) -> crate::BitWriter<'_, SEL_AG_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SEL_AG_INT_CLR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Write 1 to clear instantaneous bandwidth test data under limit int"]
    #[inline(always)]
    pub fn sel_ag2_record_cnt_under_limit_int_clr(
        &mut self,
    ) -> crate::BitWriter<'_, SEL_AG_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SEL_AG_INT_CLR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Write 1 to clear instantaneous bandwidth test data under limit int"]
    #[inline(always)]
    pub fn sel_ag3_record_cnt_under_limit_int_clr(
        &mut self,
    ) -> crate::BitWriter<'_, SEL_AG_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SEL_AG_INT_CLR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Write 1 to clear instantaneous bandwidth test data under limit int"]
    #[inline(always)]
    pub fn sel_ag4_record_cnt_under_limit_int_clr(
        &mut self,
    ) -> crate::BitWriter<'_, SEL_AG_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SEL_AG_INT_CLR_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Write 1 to clear instantaneous bandwidth test data under limit int"]
    #[inline(always)]
    pub fn sel_ag5_record_cnt_under_limit_int_clr(
        &mut self,
    ) -> crate::BitWriter<'_, SEL_AG_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SEL_AG_INT_CLR_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Write 1 to clear instantaneous bandwidth test data under limit int"]
    #[inline(always)]
    pub fn sel_ag6_record_cnt_under_limit_int_clr(
        &mut self,
    ) -> crate::BitWriter<'_, SEL_AG_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SEL_AG_INT_CLR_SPEC>>::new(self, 6)
    }
}
#[doc = "`SEL_AG_INT_CLR` register"]
pub struct SEL_AG_INT_CLR_SPEC;
unsafe impl crate::RegisterSpec for SEL_AG_INT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
