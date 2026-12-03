#[doc = "Register `APB_FREQ_CTRL0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `APB_FREQ_CTRL0` writer"]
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
    #[doc = "Bits 0:7 - need_des"]
    #[inline(always)]
    pub fn apb_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:10 - need_des"]
    #[inline(always)]
    pub fn apb_clk_div_numerator(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 7) as u8)
    }
    #[doc = "Bits 11:13 - need_des"]
    #[inline(always)]
    pub fn apb_clk_div_denominator(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 11) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - need_des"]
    #[inline(always)]
    pub fn apb_clk_div_num(&mut self) -> crate::FieldWriter<'_, APB_FREQ_CTRL0_SPEC, 8> {
        <crate::FieldWriter<'_, APB_FREQ_CTRL0_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:10 - need_des"]
    #[inline(always)]
    pub fn apb_clk_div_numerator(&mut self) -> crate::FieldWriter<'_, APB_FREQ_CTRL0_SPEC, 3> {
        <crate::FieldWriter<'_, APB_FREQ_CTRL0_SPEC, 3>>::new(self, 8)
    }
    #[doc = "Bits 11:13 - need_des"]
    #[inline(always)]
    pub fn apb_clk_div_denominator(&mut self) -> crate::FieldWriter<'_, APB_FREQ_CTRL0_SPEC, 3> {
        <crate::FieldWriter<'_, APB_FREQ_CTRL0_SPEC, 3>>::new(self, 11)
    }
}
#[doc = "`APB_FREQ_CTRL0` register"]
pub struct APB_FREQ_CTRL0_SPEC;
unsafe impl crate::RegisterSpec for APB_FREQ_CTRL0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x01;
}
