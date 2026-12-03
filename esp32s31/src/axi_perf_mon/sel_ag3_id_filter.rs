#[doc = "Register `SEL_AG3_ID_FILTER` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SEL_AG3_ID_FILTER` writer"]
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
    #[doc = "Bits 0:6 - Use with mask, no mask bits must same as filter bits, the pass filter"]
    #[inline(always)]
    pub fn sel_ag3_rd_id_filter(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bits 7:13 - Use with mask, no mask bits must same as filter bits, the pass filter"]
    #[inline(always)]
    pub fn sel_ag3_wr_id_filter(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 0x7f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:6 - Use with mask, no mask bits must same as filter bits, the pass filter"]
    #[inline(always)]
    pub fn sel_ag3_rd_id_filter(&mut self) -> crate::FieldWriter<'_, SEL_AG3_ID_FILTER_SPEC, 7> {
        <crate::FieldWriter<'_, SEL_AG3_ID_FILTER_SPEC, 7>>::new(self, 0)
    }
    #[doc = "Bits 7:13 - Use with mask, no mask bits must same as filter bits, the pass filter"]
    #[inline(always)]
    pub fn sel_ag3_wr_id_filter(&mut self) -> crate::FieldWriter<'_, SEL_AG3_ID_FILTER_SPEC, 7> {
        <crate::FieldWriter<'_, SEL_AG3_ID_FILTER_SPEC, 7>>::new(self, 7)
    }
}
#[doc = "`SEL_AG3_ID_FILTER` register"]
pub struct SEL_AG3_ID_FILTER_SPEC;
unsafe impl crate::RegisterSpec for SEL_AG3_ID_FILTER_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
