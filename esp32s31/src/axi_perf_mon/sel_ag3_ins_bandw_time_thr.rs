#[doc = "Register `SEL_AG3_INS_BANDW_TIME_THR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SEL_AG3_INS_BANDW_TIME_THR` writer"]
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
    #[doc = "Bits 0:15 - Read instantaneous bandwidth test time limit, counter data num in this time unit, and will fresh counter to count again"]
    #[inline(always)]
    pub fn sel_ag3_rd_ins_bandw_time_thr(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Wirte instantaneous bandwidth test time limit, counter data num in this time unit, and will fresh counter to count again"]
    #[inline(always)]
    pub fn sel_ag3_wr_ins_bandw_time_thr(&self) -> crate::FieldReader<u16> {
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
    #[doc = "Bits 0:15 - Read instantaneous bandwidth test time limit, counter data num in this time unit, and will fresh counter to count again"]
    #[inline(always)]
    pub fn sel_ag3_rd_ins_bandw_time_thr(
        &mut self,
    ) -> crate::FieldWriter<'_, SEL_AG3_INS_BANDW_TIME_THR_SPEC, 16, u16> {
        <crate::FieldWriter<'_, SEL_AG3_INS_BANDW_TIME_THR_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:31 - Wirte instantaneous bandwidth test time limit, counter data num in this time unit, and will fresh counter to count again"]
    #[inline(always)]
    pub fn sel_ag3_wr_ins_bandw_time_thr(
        &mut self,
    ) -> crate::FieldWriter<'_, SEL_AG3_INS_BANDW_TIME_THR_SPEC, 16, u16> {
        <crate::FieldWriter<'_, SEL_AG3_INS_BANDW_TIME_THR_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`SEL_AG3_INS_BANDW_TIME_THR` register"]
pub struct SEL_AG3_INS_BANDW_TIME_THR_SPEC;
unsafe impl crate::RegisterSpec for SEL_AG3_INS_BANDW_TIME_THR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
