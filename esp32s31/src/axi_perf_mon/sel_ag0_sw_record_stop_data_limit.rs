#[doc = "Register `SEL_AG0_SW_RECORD_STOP_DATA_LIMIT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SEL_AG0_SW_RECORD_STOP_DATA_LIMIT` writer"]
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
    #[doc = "Bits 0:15 - Read instantaneous bandwidth test data lower limit, when touch this limit, intr enable"]
    #[inline(always)]
    pub fn sel_ag0_sw_record_stop_rd_data_limit(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Read instantaneous bandwidth test data lower limit, when touch this limit, intr enable"]
    #[inline(always)]
    pub fn sel_ag0_sw_record_stop_wr_data_limit(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15 - Read instantaneous bandwidth test data lower limit, when touch this limit, intr enable"]
    #[inline(always)]
    pub fn sel_ag0_sw_record_stop_rd_data_limit(
        &mut self,
    ) -> crate::FieldWriter<'_, SEL_AG0_SW_RECORD_STOP_DATA_LIMIT_SPEC, 16, u16> {
        <crate::FieldWriter<'_, SEL_AG0_SW_RECORD_STOP_DATA_LIMIT_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:31 - Read instantaneous bandwidth test data lower limit, when touch this limit, intr enable"]
    #[inline(always)]
    pub fn sel_ag0_sw_record_stop_wr_data_limit(
        &mut self,
    ) -> crate::FieldWriter<'_, SEL_AG0_SW_RECORD_STOP_DATA_LIMIT_SPEC, 16, u16> {
        <crate::FieldWriter<'_, SEL_AG0_SW_RECORD_STOP_DATA_LIMIT_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`SEL_AG0_SW_RECORD_STOP_DATA_LIMIT` register"]
pub struct SEL_AG0_SW_RECORD_STOP_DATA_LIMIT_SPEC;
unsafe impl crate::RegisterSpec for SEL_AG0_SW_RECORD_STOP_DATA_LIMIT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
