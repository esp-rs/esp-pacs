#[doc = "Register `READER1_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `READER1_CTRL` writer"]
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
    #[doc = "Bits 0:7 - Clock divider."]
    #[inline(always)]
    pub fn sar1_clk_div(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 18 - N/A"]
    #[inline(always)]
    pub fn sar1_clk_gated(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bits 19:26 - N/A"]
    #[inline(always)]
    pub fn sar1_sample_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 19) & 0xff) as u8)
    }
    #[doc = "Bit 28 - Invert SAR ADC1 data."]
    #[inline(always)]
    pub fn sar1_data_inv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Enable saradc1 to send out interrupt."]
    #[inline(always)]
    pub fn sar1_int_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bits 30:31 - Force enable adc en_pad to analog circuit 2'b11: force enable ."]
    #[inline(always)]
    pub fn sar1_en_pad_force_enable(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - Clock divider."]
    #[inline(always)]
    pub fn sar1_clk_div(&mut self) -> crate::FieldWriter<'_, READER1_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, READER1_CTRL_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bit 18 - N/A"]
    #[inline(always)]
    pub fn sar1_clk_gated(&mut self) -> crate::BitWriter<'_, READER1_CTRL_SPEC> {
        <crate::BitWriter<'_, READER1_CTRL_SPEC>>::new(self, 18)
    }
    #[doc = "Bits 19:26 - N/A"]
    #[inline(always)]
    pub fn sar1_sample_num(&mut self) -> crate::FieldWriter<'_, READER1_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, READER1_CTRL_SPEC, 8>>::new(self, 19)
    }
    #[doc = "Bit 28 - Invert SAR ADC1 data."]
    #[inline(always)]
    pub fn sar1_data_inv(&mut self) -> crate::BitWriter<'_, READER1_CTRL_SPEC> {
        <crate::BitWriter<'_, READER1_CTRL_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Enable saradc1 to send out interrupt."]
    #[inline(always)]
    pub fn sar1_int_en(&mut self) -> crate::BitWriter<'_, READER1_CTRL_SPEC> {
        <crate::BitWriter<'_, READER1_CTRL_SPEC>>::new(self, 29)
    }
    #[doc = "Bits 30:31 - Force enable adc en_pad to analog circuit 2'b11: force enable ."]
    #[inline(always)]
    pub fn sar1_en_pad_force_enable(&mut self) -> crate::FieldWriter<'_, READER1_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, READER1_CTRL_SPEC, 2>>::new(self, 30)
    }
}
#[doc = "`READER1_CTRL` register"]
pub struct READER1_CTRL_SPEC;
unsafe impl crate::RegisterSpec for READER1_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x2004_0002;
}
