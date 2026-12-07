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
    #[doc = "Bits 0:7 - need_des"]
    #[inline(always)]
    pub fn lp_adc_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 28:29 - need_des"]
    #[inline(always)]
    pub fn lp_adc_clk_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 3) as u8)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn lp_adc_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn lp_adc_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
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
    pub fn lp_adc_div_num(&mut self) -> crate::FieldWriter<'_, ADC_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, ADC_CTRL_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 28:29 - need_des"]
    #[inline(always)]
    pub fn lp_adc_clk_sel(&mut self) -> crate::FieldWriter<'_, ADC_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, ADC_CTRL_SPEC, 2>>::new(self, 28)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn lp_adc_clk_en(&mut self) -> crate::BitWriter<'_, ADC_CTRL_SPEC> {
        <crate::BitWriter<'_, ADC_CTRL_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn lp_adc_rst_en(&mut self) -> crate::BitWriter<'_, ADC_CTRL_SPEC> {
        <crate::BitWriter<'_, ADC_CTRL_SPEC>>::new(self, 31)
    }
}
#[doc = "`ADC_CTRL` register"]
pub struct ADC_CTRL_SPEC;
unsafe impl crate::RegisterSpec for ADC_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x4000_0004;
}
