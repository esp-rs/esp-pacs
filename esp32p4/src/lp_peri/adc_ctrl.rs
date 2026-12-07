#[doc = "Register `ADC_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ADC_CTRL` writer"]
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
    #[doc = "Bit 6 - need_des"]
    #[inline(always)]
    pub fn sar2_clk_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - need_des"]
    #[inline(always)]
    pub fn sar1_clk_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:15 - need_des"]
    #[inline(always)]
    pub fn lpadc_func_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - need_des"]
    #[inline(always)]
    pub fn lpadc_sar2_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - need_des"]
    #[inline(always)]
    pub fn lpadc_sar1_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 6 - need_des"]
    #[inline(always)]
    pub fn sar2_clk_force_on(&mut self) -> crate::BitWriter<'_, ADC_CTRL_SPEC> {
        <crate::BitWriter<'_, ADC_CTRL_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - need_des"]
    #[inline(always)]
    pub fn sar1_clk_force_on(&mut self) -> crate::BitWriter<'_, ADC_CTRL_SPEC> {
        <crate::BitWriter<'_, ADC_CTRL_SPEC>>::new(self, 7)
    }
    #[doc = "Bits 8:15 - need_des"]
    #[inline(always)]
    pub fn lpadc_func_div_num(&mut self) -> crate::FieldWriter<'_, ADC_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, ADC_CTRL_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - need_des"]
    #[inline(always)]
    pub fn lpadc_sar2_div_num(&mut self) -> crate::FieldWriter<'_, ADC_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, ADC_CTRL_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bits 24:31 - need_des"]
    #[inline(always)]
    pub fn lpadc_sar1_div_num(&mut self) -> crate::FieldWriter<'_, ADC_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, ADC_CTRL_SPEC, 8>>::new(self, 24)
    }
}
#[doc = "`ADC_CTRL` register"]
pub struct ADC_CTRL_SPEC;
unsafe impl crate::RegisterSpec for ADC_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0404_0400;
}
