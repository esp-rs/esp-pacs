#[doc = "Register `PAD_DAC1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PAD_DAC1` writer"]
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
    #[doc = "Bits 3:10 - PDAC1_DAC"]
    #[inline(always)]
    pub fn pdac1_dac(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 0xff) as u8)
    }
    #[doc = "Bit 11 - PDAC1_XPD_DAC"]
    #[inline(always)]
    pub fn pdac1_xpd_dac(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - 1: use reg_pdac1_xpd_dac to control PDAC1_XPD_DAC,0: use SAR ADC FSM to control PDAC1_XPD_DAC"]
    #[inline(always)]
    pub fn pdac1_dac_xpd_force(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - input enable in work mode"]
    #[inline(always)]
    pub fn pdac1_fun_ie(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - output enable in sleep mode"]
    #[inline(always)]
    pub fn pdac1_slp_oe(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - input enable in sleep mode"]
    #[inline(always)]
    pub fn pdac1_slp_ie(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - 1: enable sleep mode during sleep,0: no sleep mode"]
    #[inline(always)]
    pub fn pdac1_slp_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 17:18 - PDAC1 function sel"]
    #[inline(always)]
    pub fn pdac1_fun_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 3) as u8)
    }
    #[doc = "Bit 19 - 1: use RTC GPIO,0: use digital GPIO"]
    #[inline(always)]
    pub fn pdac1_mux_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 27 - PDAC1_RUE"]
    #[inline(always)]
    pub fn pdac1_rue(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - PDAC1_RDE"]
    #[inline(always)]
    pub fn pdac1_rde(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 29:30 - PDAC1_DRV"]
    #[inline(always)]
    pub fn pdac1_drv(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 29) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 3:10 - PDAC1_DAC"]
    #[inline(always)]
    pub fn pdac1_dac(&mut self) -> crate::FieldWriter<'_, PAD_DAC1_SPEC, 8> {
        <crate::FieldWriter<'_, PAD_DAC1_SPEC, 8>>::new(self, 3)
    }
    #[doc = "Bit 11 - PDAC1_XPD_DAC"]
    #[inline(always)]
    pub fn pdac1_xpd_dac(&mut self) -> crate::BitWriter<'_, PAD_DAC1_SPEC> {
        <crate::BitWriter<'_, PAD_DAC1_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - 1: use reg_pdac1_xpd_dac to control PDAC1_XPD_DAC,0: use SAR ADC FSM to control PDAC1_XPD_DAC"]
    #[inline(always)]
    pub fn pdac1_dac_xpd_force(&mut self) -> crate::BitWriter<'_, PAD_DAC1_SPEC> {
        <crate::BitWriter<'_, PAD_DAC1_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - input enable in work mode"]
    #[inline(always)]
    pub fn pdac1_fun_ie(&mut self) -> crate::BitWriter<'_, PAD_DAC1_SPEC> {
        <crate::BitWriter<'_, PAD_DAC1_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - output enable in sleep mode"]
    #[inline(always)]
    pub fn pdac1_slp_oe(&mut self) -> crate::BitWriter<'_, PAD_DAC1_SPEC> {
        <crate::BitWriter<'_, PAD_DAC1_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - input enable in sleep mode"]
    #[inline(always)]
    pub fn pdac1_slp_ie(&mut self) -> crate::BitWriter<'_, PAD_DAC1_SPEC> {
        <crate::BitWriter<'_, PAD_DAC1_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - 1: enable sleep mode during sleep,0: no sleep mode"]
    #[inline(always)]
    pub fn pdac1_slp_sel(&mut self) -> crate::BitWriter<'_, PAD_DAC1_SPEC> {
        <crate::BitWriter<'_, PAD_DAC1_SPEC>>::new(self, 16)
    }
    #[doc = "Bits 17:18 - PDAC1 function sel"]
    #[inline(always)]
    pub fn pdac1_fun_sel(&mut self) -> crate::FieldWriter<'_, PAD_DAC1_SPEC, 2> {
        <crate::FieldWriter<'_, PAD_DAC1_SPEC, 2>>::new(self, 17)
    }
    #[doc = "Bit 19 - 1: use RTC GPIO,0: use digital GPIO"]
    #[inline(always)]
    pub fn pdac1_mux_sel(&mut self) -> crate::BitWriter<'_, PAD_DAC1_SPEC> {
        <crate::BitWriter<'_, PAD_DAC1_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 27 - PDAC1_RUE"]
    #[inline(always)]
    pub fn pdac1_rue(&mut self) -> crate::BitWriter<'_, PAD_DAC1_SPEC> {
        <crate::BitWriter<'_, PAD_DAC1_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - PDAC1_RDE"]
    #[inline(always)]
    pub fn pdac1_rde(&mut self) -> crate::BitWriter<'_, PAD_DAC1_SPEC> {
        <crate::BitWriter<'_, PAD_DAC1_SPEC>>::new(self, 28)
    }
    #[doc = "Bits 29:30 - PDAC1_DRV"]
    #[inline(always)]
    pub fn pdac1_drv(&mut self) -> crate::FieldWriter<'_, PAD_DAC1_SPEC, 2> {
        <crate::FieldWriter<'_, PAD_DAC1_SPEC, 2>>::new(self, 29)
    }
}
#[doc = "`PAD_DAC1` register"]
pub struct PAD_DAC1_SPEC;
unsafe impl crate::RegisterSpec for PAD_DAC1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x4000_0000;
}
