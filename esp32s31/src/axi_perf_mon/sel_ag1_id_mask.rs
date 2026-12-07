#[doc = "Register `SEL_AG1_ID_MASK` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SEL_AG1_ID_MASK` writer"]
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
    #[doc = "Bits 0:6 - Read id mask, ignore mask id bits"]
    #[inline(always)]
    pub fn sel_ag1_rd_id_mask(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bits 7:13 - Write id mask, ignore mask id bits"]
    #[inline(always)]
    pub fn sel_ag1_wr_id_mask(&self) -> crate::FieldReader {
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
    #[doc = "Bits 0:6 - Read id mask, ignore mask id bits"]
    #[inline(always)]
    pub fn sel_ag1_rd_id_mask(&mut self) -> crate::FieldWriter<'_, SEL_AG1_ID_MASK_SPEC, 7> {
        <crate::FieldWriter<'_, SEL_AG1_ID_MASK_SPEC, 7>>::new(self, 0)
    }
    #[doc = "Bits 7:13 - Write id mask, ignore mask id bits"]
    #[inline(always)]
    pub fn sel_ag1_wr_id_mask(&mut self) -> crate::FieldWriter<'_, SEL_AG1_ID_MASK_SPEC, 7> {
        <crate::FieldWriter<'_, SEL_AG1_ID_MASK_SPEC, 7>>::new(self, 7)
    }
}
#[doc = "`SEL_AG1_ID_MASK` register"]
pub struct SEL_AG1_ID_MASK_SPEC;
unsafe impl crate::RegisterSpec for SEL_AG1_ID_MASK_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
