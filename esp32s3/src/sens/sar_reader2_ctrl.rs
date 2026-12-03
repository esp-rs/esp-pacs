#[doc = "Register `SAR_READER2_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SAR_READER2_CTRL` writer"]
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
    #[doc = "Bits 0:7 - clock divider"]
    #[inline(always)]
    pub fn sar_sar2_clk_div(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 16:17 - wait arbit stable after sar_done"]
    #[inline(always)]
    pub fn sar_sar2_wait_arb_cycle(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bit 18 - ******* Description ***********"]
    #[inline(always)]
    pub fn sar_sar2_clk_gated(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bits 19:26 - ******* Description ***********"]
    #[inline(always)]
    pub fn sar_sar2_sample_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 19) & 0xff) as u8)
    }
    #[doc = "Bit 29 - Invert SAR ADC2 data"]
    #[inline(always)]
    pub fn sar_sar2_data_inv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - enable saradc2 to send out interrupt"]
    #[inline(always)]
    pub fn sar_sar2_int_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - clock divider"]
    #[inline(always)]
    pub fn sar_sar2_clk_div(&mut self) -> crate::FieldWriter<'_, SAR_READER2_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, SAR_READER2_CTRL_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 16:17 - wait arbit stable after sar_done"]
    #[inline(always)]
    pub fn sar_sar2_wait_arb_cycle(&mut self) -> crate::FieldWriter<'_, SAR_READER2_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, SAR_READER2_CTRL_SPEC, 2>>::new(self, 16)
    }
    #[doc = "Bit 18 - ******* Description ***********"]
    #[inline(always)]
    pub fn sar_sar2_clk_gated(&mut self) -> crate::BitWriter<'_, SAR_READER2_CTRL_SPEC> {
        <crate::BitWriter<'_, SAR_READER2_CTRL_SPEC>>::new(self, 18)
    }
    #[doc = "Bits 19:26 - ******* Description ***********"]
    #[inline(always)]
    pub fn sar_sar2_sample_num(&mut self) -> crate::FieldWriter<'_, SAR_READER2_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, SAR_READER2_CTRL_SPEC, 8>>::new(self, 19)
    }
    #[doc = "Bit 29 - Invert SAR ADC2 data"]
    #[inline(always)]
    pub fn sar_sar2_data_inv(&mut self) -> crate::BitWriter<'_, SAR_READER2_CTRL_SPEC> {
        <crate::BitWriter<'_, SAR_READER2_CTRL_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - enable saradc2 to send out interrupt"]
    #[inline(always)]
    pub fn sar_sar2_int_en(&mut self) -> crate::BitWriter<'_, SAR_READER2_CTRL_SPEC> {
        <crate::BitWriter<'_, SAR_READER2_CTRL_SPEC>>::new(self, 30)
    }
}
#[doc = "`SAR_READER2_CTRL` register"]
pub struct SAR_READER2_CTRL_SPEC;
unsafe impl crate::RegisterSpec for SAR_READER2_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x4005_0002;
}
