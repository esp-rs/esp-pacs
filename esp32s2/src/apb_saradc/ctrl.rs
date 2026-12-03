#[doc = "Register `CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CTRL` writer"]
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
    #[doc = "Bit 0 - 0: select FSM to start SAR ADC. 1: select software to start SAR ADC."]
    #[inline(always)]
    pub fn start_force(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Start SAR ADC by software."]
    #[inline(always)]
    pub fn start(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 3:4 - 0: single-channel scan mode. 1: double-channel scan mode. 2: alternate-channel scan mode."]
    #[inline(always)]
    pub fn work_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 3) as u8)
    }
    #[doc = "Bit 5 - 0: select SAR ADC1. 1: select SAR ADC2, only work for single-channel scan mode."]
    #[inline(always)]
    pub fn sar_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - SAR clock gate enable bit."]
    #[inline(always)]
    pub fn sar_clk_gated(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 7:14 - SAR clock divider"]
    #[inline(always)]
    pub fn sar_clk_div(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 0xff) as u8)
    }
    #[doc = "Bits 15:18 - 0 ~ 15 means length 1 ~ 16"]
    #[inline(always)]
    pub fn sar1_patt_len(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 15) & 0x0f) as u8)
    }
    #[doc = "Bits 19:22 - 0 ~ 15 means length 1 ~ 16"]
    #[inline(always)]
    pub fn sar2_patt_len(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 19) & 0x0f) as u8)
    }
    #[doc = "Bit 23 - Clear the pointer of pattern table for DIG ADC1 CTRL."]
    #[inline(always)]
    pub fn sar1_patt_p_clear(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - Clear the pointer of pattern table for DIG ADC2 CTRL."]
    #[inline(always)]
    pub fn sar2_patt_p_clear(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - 1: sar_sel will be coded to the MSB of the 16-bit output data, in this case the resolution should not be larger than 11 bits."]
    #[inline(always)]
    pub fn data_sar_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - 1: I2S input data is from SAR ADC (for DMA), 0: I2S input data is from GPIO matrix"]
    #[inline(always)]
    pub fn data_to_i2s(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bits 27:28 - Force option to xpd sar blocks."]
    #[inline(always)]
    pub fn xpd_sar_force(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 27) & 3) as u8)
    }
    #[doc = "Bits 30:31 - Wait arbit signal stable after sar_done."]
    #[inline(always)]
    pub fn wait_arb_cycle(&self) -> crate::FieldReader {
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
    #[doc = "Bit 0 - 0: select FSM to start SAR ADC. 1: select software to start SAR ADC."]
    #[inline(always)]
    pub fn start_force(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Start SAR ADC by software."]
    #[inline(always)]
    pub fn start(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 3:4 - 0: single-channel scan mode. 1: double-channel scan mode. 2: alternate-channel scan mode."]
    #[inline(always)]
    pub fn work_mode(&mut self) -> crate::FieldWriter<'_, CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, CTRL_SPEC, 2>>::new(self, 3)
    }
    #[doc = "Bit 5 - 0: select SAR ADC1. 1: select SAR ADC2, only work for single-channel scan mode."]
    #[inline(always)]
    pub fn sar_sel(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - SAR clock gate enable bit."]
    #[inline(always)]
    pub fn sar_clk_gated(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 6)
    }
    #[doc = "Bits 7:14 - SAR clock divider"]
    #[inline(always)]
    pub fn sar_clk_div(&mut self) -> crate::FieldWriter<'_, CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, CTRL_SPEC, 8>>::new(self, 7)
    }
    #[doc = "Bits 15:18 - 0 ~ 15 means length 1 ~ 16"]
    #[inline(always)]
    pub fn sar1_patt_len(&mut self) -> crate::FieldWriter<'_, CTRL_SPEC, 4> {
        <crate::FieldWriter<'_, CTRL_SPEC, 4>>::new(self, 15)
    }
    #[doc = "Bits 19:22 - 0 ~ 15 means length 1 ~ 16"]
    #[inline(always)]
    pub fn sar2_patt_len(&mut self) -> crate::FieldWriter<'_, CTRL_SPEC, 4> {
        <crate::FieldWriter<'_, CTRL_SPEC, 4>>::new(self, 19)
    }
    #[doc = "Bit 23 - Clear the pointer of pattern table for DIG ADC1 CTRL."]
    #[inline(always)]
    pub fn sar1_patt_p_clear(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - Clear the pointer of pattern table for DIG ADC2 CTRL."]
    #[inline(always)]
    pub fn sar2_patt_p_clear(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - 1: sar_sel will be coded to the MSB of the 16-bit output data, in this case the resolution should not be larger than 11 bits."]
    #[inline(always)]
    pub fn data_sar_sel(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - 1: I2S input data is from SAR ADC (for DMA), 0: I2S input data is from GPIO matrix"]
    #[inline(always)]
    pub fn data_to_i2s(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 26)
    }
    #[doc = "Bits 27:28 - Force option to xpd sar blocks."]
    #[inline(always)]
    pub fn xpd_sar_force(&mut self) -> crate::FieldWriter<'_, CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, CTRL_SPEC, 2>>::new(self, 27)
    }
    #[doc = "Bits 30:31 - Wait arbit signal stable after sar_done."]
    #[inline(always)]
    pub fn wait_arb_cycle(&mut self) -> crate::FieldWriter<'_, CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, CTRL_SPEC, 2>>::new(self, 30)
    }
}
#[doc = "`CTRL` register"]
pub struct CTRL_SPEC;
unsafe impl crate::RegisterSpec for CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x407f_8240;
}
