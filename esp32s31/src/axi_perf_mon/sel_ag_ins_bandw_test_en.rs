#[doc = "Register `SEL_AG_INS_BANDW_TEST_EN` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SEL_AG_INS_BANDW_TEST_EN` writer"]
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
    #[doc = "Bit 0 - Enable Read instantaneous bandwidth test for all select agent in the same time"]
    #[inline(always)]
    pub fn sel_ag0_rd_ins_bandw_test_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Enable Read instantaneous bandwidth test for all select agent in the same time"]
    #[inline(always)]
    pub fn sel_ag0_wr_ins_bandw_test_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Enable Read instantaneous bandwidth test for all select agent in the same time"]
    #[inline(always)]
    pub fn sel_ag1_rd_ins_bandw_test_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Enable Read instantaneous bandwidth test for all select agent in the same time"]
    #[inline(always)]
    pub fn sel_ag1_wr_ins_bandw_test_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Enable Read instantaneous bandwidth test for all select agent in the same time"]
    #[inline(always)]
    pub fn sel_ag2_rd_ins_bandw_test_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Enable Read instantaneous bandwidth test for all select agent in the same time"]
    #[inline(always)]
    pub fn sel_ag2_wr_ins_bandw_test_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Enable Read instantaneous bandwidth test for all select agent in the same time"]
    #[inline(always)]
    pub fn sel_ag3_rd_ins_bandw_test_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Enable Read instantaneous bandwidth test for all select agent in the same time"]
    #[inline(always)]
    pub fn sel_ag3_wr_ins_bandw_test_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Enable Read instantaneous bandwidth test for all select agent in the same time"]
    #[inline(always)]
    pub fn sel_ag4_rd_ins_bandw_test_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Enable Read instantaneous bandwidth test for all select agent in the same time"]
    #[inline(always)]
    pub fn sel_ag4_wr_ins_bandw_test_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Enable Read instantaneous bandwidth test for all select agent in the same time"]
    #[inline(always)]
    pub fn sel_ag5_rd_ins_bandw_test_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Enable Read instantaneous bandwidth test for all select agent in the same time"]
    #[inline(always)]
    pub fn sel_ag5_wr_ins_bandw_test_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Enable Read instantaneous bandwidth test for all select agent in the same time"]
    #[inline(always)]
    pub fn sel_ag6_rd_ins_bandw_test_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Enable Read instantaneous bandwidth test for all select agent in the same time"]
    #[inline(always)]
    pub fn sel_ag6_wr_ins_bandw_test_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Enable Read instantaneous bandwidth test for all select agent in the same time"]
    #[inline(always)]
    pub fn sel_ag0_rd_ins_bandw_test_en(
        &mut self,
    ) -> crate::BitWriter<'_, SEL_AG_INS_BANDW_TEST_EN_SPEC> {
        <crate::BitWriter<'_, SEL_AG_INS_BANDW_TEST_EN_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Enable Read instantaneous bandwidth test for all select agent in the same time"]
    #[inline(always)]
    pub fn sel_ag0_wr_ins_bandw_test_en(
        &mut self,
    ) -> crate::BitWriter<'_, SEL_AG_INS_BANDW_TEST_EN_SPEC> {
        <crate::BitWriter<'_, SEL_AG_INS_BANDW_TEST_EN_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Enable Read instantaneous bandwidth test for all select agent in the same time"]
    #[inline(always)]
    pub fn sel_ag1_rd_ins_bandw_test_en(
        &mut self,
    ) -> crate::BitWriter<'_, SEL_AG_INS_BANDW_TEST_EN_SPEC> {
        <crate::BitWriter<'_, SEL_AG_INS_BANDW_TEST_EN_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Enable Read instantaneous bandwidth test for all select agent in the same time"]
    #[inline(always)]
    pub fn sel_ag1_wr_ins_bandw_test_en(
        &mut self,
    ) -> crate::BitWriter<'_, SEL_AG_INS_BANDW_TEST_EN_SPEC> {
        <crate::BitWriter<'_, SEL_AG_INS_BANDW_TEST_EN_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Enable Read instantaneous bandwidth test for all select agent in the same time"]
    #[inline(always)]
    pub fn sel_ag2_rd_ins_bandw_test_en(
        &mut self,
    ) -> crate::BitWriter<'_, SEL_AG_INS_BANDW_TEST_EN_SPEC> {
        <crate::BitWriter<'_, SEL_AG_INS_BANDW_TEST_EN_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Enable Read instantaneous bandwidth test for all select agent in the same time"]
    #[inline(always)]
    pub fn sel_ag2_wr_ins_bandw_test_en(
        &mut self,
    ) -> crate::BitWriter<'_, SEL_AG_INS_BANDW_TEST_EN_SPEC> {
        <crate::BitWriter<'_, SEL_AG_INS_BANDW_TEST_EN_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Enable Read instantaneous bandwidth test for all select agent in the same time"]
    #[inline(always)]
    pub fn sel_ag3_rd_ins_bandw_test_en(
        &mut self,
    ) -> crate::BitWriter<'_, SEL_AG_INS_BANDW_TEST_EN_SPEC> {
        <crate::BitWriter<'_, SEL_AG_INS_BANDW_TEST_EN_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Enable Read instantaneous bandwidth test for all select agent in the same time"]
    #[inline(always)]
    pub fn sel_ag3_wr_ins_bandw_test_en(
        &mut self,
    ) -> crate::BitWriter<'_, SEL_AG_INS_BANDW_TEST_EN_SPEC> {
        <crate::BitWriter<'_, SEL_AG_INS_BANDW_TEST_EN_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Enable Read instantaneous bandwidth test for all select agent in the same time"]
    #[inline(always)]
    pub fn sel_ag4_rd_ins_bandw_test_en(
        &mut self,
    ) -> crate::BitWriter<'_, SEL_AG_INS_BANDW_TEST_EN_SPEC> {
        <crate::BitWriter<'_, SEL_AG_INS_BANDW_TEST_EN_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Enable Read instantaneous bandwidth test for all select agent in the same time"]
    #[inline(always)]
    pub fn sel_ag4_wr_ins_bandw_test_en(
        &mut self,
    ) -> crate::BitWriter<'_, SEL_AG_INS_BANDW_TEST_EN_SPEC> {
        <crate::BitWriter<'_, SEL_AG_INS_BANDW_TEST_EN_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Enable Read instantaneous bandwidth test for all select agent in the same time"]
    #[inline(always)]
    pub fn sel_ag5_rd_ins_bandw_test_en(
        &mut self,
    ) -> crate::BitWriter<'_, SEL_AG_INS_BANDW_TEST_EN_SPEC> {
        <crate::BitWriter<'_, SEL_AG_INS_BANDW_TEST_EN_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Enable Read instantaneous bandwidth test for all select agent in the same time"]
    #[inline(always)]
    pub fn sel_ag5_wr_ins_bandw_test_en(
        &mut self,
    ) -> crate::BitWriter<'_, SEL_AG_INS_BANDW_TEST_EN_SPEC> {
        <crate::BitWriter<'_, SEL_AG_INS_BANDW_TEST_EN_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Enable Read instantaneous bandwidth test for all select agent in the same time"]
    #[inline(always)]
    pub fn sel_ag6_rd_ins_bandw_test_en(
        &mut self,
    ) -> crate::BitWriter<'_, SEL_AG_INS_BANDW_TEST_EN_SPEC> {
        <crate::BitWriter<'_, SEL_AG_INS_BANDW_TEST_EN_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Enable Read instantaneous bandwidth test for all select agent in the same time"]
    #[inline(always)]
    pub fn sel_ag6_wr_ins_bandw_test_en(
        &mut self,
    ) -> crate::BitWriter<'_, SEL_AG_INS_BANDW_TEST_EN_SPEC> {
        <crate::BitWriter<'_, SEL_AG_INS_BANDW_TEST_EN_SPEC>>::new(self, 13)
    }
}
#[doc = "`SEL_AG_INS_BANDW_TEST_EN` register"]
pub struct SEL_AG_INS_BANDW_TEST_EN_SPEC;
unsafe impl crate::RegisterSpec for SEL_AG_INS_BANDW_TEST_EN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
