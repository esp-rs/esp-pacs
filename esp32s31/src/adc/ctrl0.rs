#[doc = "Register `CTRL0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CTRL0` writer"]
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
    #[doc = "Bits 2:3 - SAR clock divider"]
    #[inline(always)]
    pub fn sar1_trigger_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 14:17 - 0 ~ 15 means length 1 ~ 16"]
    #[inline(always)]
    pub fn sar1_patt_len(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 0x0f) as u8)
    }
    #[doc = "Bit 23 - 1: select meas start as table update 0:select mead done as table update"]
    #[inline(always)]
    pub fn sar1_patt_type(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - 1: sar_sel will be coded by the MSB of the 16-bit output data, in this case the resolution should not be larger than 11 bits."]
    #[inline(always)]
    pub fn sar1_clk_pos_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - 1: I2S input data is from SAR ADC (for DMA), 0: I2S input data is from GPIO matrix"]
    #[inline(always)]
    pub fn sar1_continue_mode_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bits 26:27 - force option to xpd sar1 blocks"]
    #[inline(always)]
    pub fn xpd_sar1_force(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 26) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - need_des"]
    #[inline(always)]
    pub fn sar1_trigger_stop(&mut self) -> crate::BitWriter<'_, CTRL0_SPEC> {
        <crate::BitWriter<'_, CTRL0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn sar1_trigger_start(&mut self) -> crate::BitWriter<'_, CTRL0_SPEC> {
        <crate::BitWriter<'_, CTRL0_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:3 - SAR clock divider"]
    #[inline(always)]
    pub fn sar1_trigger_mode(&mut self) -> crate::FieldWriter<'_, CTRL0_SPEC, 2> {
        <crate::FieldWriter<'_, CTRL0_SPEC, 2>>::new(self, 2)
    }
    #[doc = "Bits 14:17 - 0 ~ 15 means length 1 ~ 16"]
    #[inline(always)]
    pub fn sar1_patt_len(&mut self) -> crate::FieldWriter<'_, CTRL0_SPEC, 4> {
        <crate::FieldWriter<'_, CTRL0_SPEC, 4>>::new(self, 14)
    }
    #[doc = "Bit 22 - clear the pointer of pattern table for DIG ADC1 CTRL"]
    #[inline(always)]
    pub fn sar1_patt_p_clear(&mut self) -> crate::BitWriter<'_, CTRL0_SPEC> {
        <crate::BitWriter<'_, CTRL0_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - 1: select meas start as table update 0:select mead done as table update"]
    #[inline(always)]
    pub fn sar1_patt_type(&mut self) -> crate::BitWriter<'_, CTRL0_SPEC> {
        <crate::BitWriter<'_, CTRL0_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - 1: sar_sel will be coded by the MSB of the 16-bit output data, in this case the resolution should not be larger than 11 bits."]
    #[inline(always)]
    pub fn sar1_clk_pos_sel(&mut self) -> crate::BitWriter<'_, CTRL0_SPEC> {
        <crate::BitWriter<'_, CTRL0_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - 1: I2S input data is from SAR ADC (for DMA), 0: I2S input data is from GPIO matrix"]
    #[inline(always)]
    pub fn sar1_continue_mode_en(&mut self) -> crate::BitWriter<'_, CTRL0_SPEC> {
        <crate::BitWriter<'_, CTRL0_SPEC>>::new(self, 25)
    }
    #[doc = "Bits 26:27 - force option to xpd sar1 blocks"]
    #[inline(always)]
    pub fn xpd_sar1_force(&mut self) -> crate::FieldWriter<'_, CTRL0_SPEC, 2> {
        <crate::FieldWriter<'_, CTRL0_SPEC, 2>>::new(self, 26)
    }
}
#[doc = "`CTRL0` register"]
pub struct CTRL0_SPEC;
unsafe impl crate::RegisterSpec for CTRL0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0003_c000;
}
