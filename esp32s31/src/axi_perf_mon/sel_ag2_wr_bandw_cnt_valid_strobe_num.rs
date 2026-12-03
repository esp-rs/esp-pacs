#[doc = "Register `SEL_AG2_WR_BANDW_CNT_VALID_STROBE_NUM` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SEL_AG2_WR_BANDW_CNT_VALID_STROBE_NUM` writer"]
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
    #[doc = "Bits 0:7 - Set this register to configure the time valid scaling multiplier"]
    #[inline(always)]
    pub fn sel_ag2_wr_bandw_time_cnt_valid_strobe_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Set this register to configure the data valid scaling multiplier"]
    #[inline(always)]
    pub fn sel_ag2_wr_bandw_data_cnt_valid_strobe_num(&self) -> crate::FieldReader {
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
    #[doc = "Bits 0:7 - Set this register to configure the time valid scaling multiplier"]
    #[inline(always)]
    pub fn sel_ag2_wr_bandw_time_cnt_valid_strobe_num(
        &mut self,
    ) -> crate::FieldWriter<'_, SEL_AG2_WR_BANDW_CNT_VALID_STROBE_NUM_SPEC, 8> {
        <crate::FieldWriter<'_, SEL_AG2_WR_BANDW_CNT_VALID_STROBE_NUM_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - Set this register to configure the data valid scaling multiplier"]
    #[inline(always)]
    pub fn sel_ag2_wr_bandw_data_cnt_valid_strobe_num(
        &mut self,
    ) -> crate::FieldWriter<'_, SEL_AG2_WR_BANDW_CNT_VALID_STROBE_NUM_SPEC, 8> {
        <crate::FieldWriter<'_, SEL_AG2_WR_BANDW_CNT_VALID_STROBE_NUM_SPEC, 8>>::new(self, 8)
    }
}
#[doc = "`SEL_AG2_WR_BANDW_CNT_VALID_STROBE_NUM` register"]
pub struct SEL_AG2_WR_BANDW_CNT_VALID_STROBE_NUM_SPEC;
unsafe impl crate::RegisterSpec for SEL_AG2_WR_BANDW_CNT_VALID_STROBE_NUM_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
