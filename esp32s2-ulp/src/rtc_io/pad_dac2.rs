#[doc = "Register `PAD_DAC2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PAD_DAC2` writer"]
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
    #[doc = "Bits 3:10 - Configure DAC_2 output when RTCIO_PDAC2_DAC_XPD_FORCE is set to 1."]
    #[inline(always)]
    pub fn pdac2_dac(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 0xff) as u8)
    }
    #[doc = "Bit 11 - When RTCIO_PDAC2_DAC_XPD_FORCE is set to 1, 1: enable DAC_2 output. 0: disable DAC_2 output."]
    #[inline(always)]
    pub fn pdac2_xpd_dac(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - 1: use RTCIO_PDAC2_XPD_DAC to control DAC_2 output. 0: use SAR ADC FSM to control DAC_2 output."]
    #[inline(always)]
    pub fn pdac2_dac_xpd_force(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Input enable in normal execution."]
    #[inline(always)]
    pub fn pdac2_fun_ie(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Output enable in sleep mode."]
    #[inline(always)]
    pub fn pdac2_slp_oe(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Input enable in sleep mode."]
    #[inline(always)]
    pub fn pdac2_slp_ie(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - 1: enable sleep mode. 0: no sleep mode."]
    #[inline(always)]
    pub fn pdac2_slp_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 17:18 - DAC_2 function selection."]
    #[inline(always)]
    pub fn pdac2_fun_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 3) as u8)
    }
    #[doc = "Bit 19 - 1: use RTC GPIO. 0: use digital GPIO."]
    #[inline(always)]
    pub fn pdac2_mux_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 27 - Pull-down enable of the pad. 1: internal pull-down enabled. 0: internal pull-down disabled."]
    #[inline(always)]
    pub fn pdac2_rue(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Pull-up enable of the pad. 1: internal pull-up enabled. 0: internal pull-up disabled."]
    #[inline(always)]
    pub fn pdac2_rde(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 29:30 - Select the drive strength of the pad. 0: ~5 mA: 1: ~10 mA. 2: ~20 mA. 3: ~40 mA."]
    #[inline(always)]
    pub fn pdac2_drv(&self) -> crate::FieldReader {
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
    #[doc = "Bits 3:10 - Configure DAC_2 output when RTCIO_PDAC2_DAC_XPD_FORCE is set to 1."]
    #[inline(always)]
    pub fn pdac2_dac(&mut self) -> crate::FieldWriter<'_, PAD_DAC2_SPEC, 8> {
        <crate::FieldWriter<'_, PAD_DAC2_SPEC, 8>>::new(self, 3)
    }
    #[doc = "Bit 11 - When RTCIO_PDAC2_DAC_XPD_FORCE is set to 1, 1: enable DAC_2 output. 0: disable DAC_2 output."]
    #[inline(always)]
    pub fn pdac2_xpd_dac(&mut self) -> crate::BitWriter<'_, PAD_DAC2_SPEC> {
        <crate::BitWriter<'_, PAD_DAC2_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - 1: use RTCIO_PDAC2_XPD_DAC to control DAC_2 output. 0: use SAR ADC FSM to control DAC_2 output."]
    #[inline(always)]
    pub fn pdac2_dac_xpd_force(&mut self) -> crate::BitWriter<'_, PAD_DAC2_SPEC> {
        <crate::BitWriter<'_, PAD_DAC2_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Input enable in normal execution."]
    #[inline(always)]
    pub fn pdac2_fun_ie(&mut self) -> crate::BitWriter<'_, PAD_DAC2_SPEC> {
        <crate::BitWriter<'_, PAD_DAC2_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Output enable in sleep mode."]
    #[inline(always)]
    pub fn pdac2_slp_oe(&mut self) -> crate::BitWriter<'_, PAD_DAC2_SPEC> {
        <crate::BitWriter<'_, PAD_DAC2_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Input enable in sleep mode."]
    #[inline(always)]
    pub fn pdac2_slp_ie(&mut self) -> crate::BitWriter<'_, PAD_DAC2_SPEC> {
        <crate::BitWriter<'_, PAD_DAC2_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - 1: enable sleep mode. 0: no sleep mode."]
    #[inline(always)]
    pub fn pdac2_slp_sel(&mut self) -> crate::BitWriter<'_, PAD_DAC2_SPEC> {
        <crate::BitWriter<'_, PAD_DAC2_SPEC>>::new(self, 16)
    }
    #[doc = "Bits 17:18 - DAC_2 function selection."]
    #[inline(always)]
    pub fn pdac2_fun_sel(&mut self) -> crate::FieldWriter<'_, PAD_DAC2_SPEC, 2> {
        <crate::FieldWriter<'_, PAD_DAC2_SPEC, 2>>::new(self, 17)
    }
    #[doc = "Bit 19 - 1: use RTC GPIO. 0: use digital GPIO."]
    #[inline(always)]
    pub fn pdac2_mux_sel(&mut self) -> crate::BitWriter<'_, PAD_DAC2_SPEC> {
        <crate::BitWriter<'_, PAD_DAC2_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 27 - Pull-down enable of the pad. 1: internal pull-down enabled. 0: internal pull-down disabled."]
    #[inline(always)]
    pub fn pdac2_rue(&mut self) -> crate::BitWriter<'_, PAD_DAC2_SPEC> {
        <crate::BitWriter<'_, PAD_DAC2_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Pull-up enable of the pad. 1: internal pull-up enabled. 0: internal pull-up disabled."]
    #[inline(always)]
    pub fn pdac2_rde(&mut self) -> crate::BitWriter<'_, PAD_DAC2_SPEC> {
        <crate::BitWriter<'_, PAD_DAC2_SPEC>>::new(self, 28)
    }
    #[doc = "Bits 29:30 - Select the drive strength of the pad. 0: ~5 mA: 1: ~10 mA. 2: ~20 mA. 3: ~40 mA."]
    #[inline(always)]
    pub fn pdac2_drv(&mut self) -> crate::FieldWriter<'_, PAD_DAC2_SPEC, 2> {
        <crate::FieldWriter<'_, PAD_DAC2_SPEC, 2>>::new(self, 29)
    }
}
#[doc = "`PAD_DAC2` register"]
pub struct PAD_DAC2_SPEC;
unsafe impl crate::RegisterSpec for PAD_DAC2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x4000_0000;
}
