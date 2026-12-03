#[doc = "Register `LUT_CMD` writer"]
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
    #[doc = "Bits 0:11 - this field configures the lut access addr, when select lsc lut, \\[11:10\\]:00 sel gb_b lut, 01 sel r_gr lut"]
    #[inline(always)]
    pub fn lut_addr(&mut self) -> crate::FieldWriter<'_, LUT_CMD_SPEC, 12, u16> {
        <crate::FieldWriter<'_, LUT_CMD_SPEC, 12, u16>>::new(self, 0)
    }
    #[doc = "Bits 12:15 - this field configures the lut selection. 0000:LSC LUT. 0001:DPC LUT. 0010:AWB LUT"]
    #[inline(always)]
    pub fn lut_num(&mut self) -> crate::FieldWriter<'_, LUT_CMD_SPEC, 4> {
        <crate::FieldWriter<'_, LUT_CMD_SPEC, 4>>::new(self, 12)
    }
    #[doc = "Bit 16 - this bit configures the access event of lut. 0:rd 1: wr"]
    #[inline(always)]
    pub fn lut_cmd(&mut self) -> crate::BitWriter<'_, LUT_CMD_SPEC> {
        <crate::BitWriter<'_, LUT_CMD_SPEC>>::new(self, 16)
    }
}
#[doc = "`LUT_CMD` register"]
pub struct LUT_CMD_SPEC;
unsafe impl crate::RegisterSpec for LUT_CMD_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
