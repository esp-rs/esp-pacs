#[doc = "Register `PAD_DAC%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PAD_DAC%s` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "the driver strength of the pad\n\nValue on reset: 2"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum DRIVE_STRENGTH {
    #[doc = "0: Weakest drive strength (~5 mA)."]
    Ma5  = 0,
    #[doc = "1: Low drive strength (~10 mA)."]
    Ma10 = 1,
    #[doc = "2: Default drive strength (~20 mA)."]
    Ma20 = 2,
    #[doc = "3: Strongest drive strength (~40 mA)."]
    Ma40 = 3,
}
impl From<DRIVE_STRENGTH> for u8 {
    #[inline(always)]
    fn from(variant: DRIVE_STRENGTH) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for DRIVE_STRENGTH {
    type Ux = u8;
}
impl crate::IsEnum for DRIVE_STRENGTH {}
impl crate::FieldReader<DRIVE_STRENGTH> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> DRIVE_STRENGTH {
        match self.bits {
            0 => DRIVE_STRENGTH::Ma5,
            1 => DRIVE_STRENGTH::Ma10,
            2 => DRIVE_STRENGTH::Ma20,
            3 => DRIVE_STRENGTH::Ma40,
            _ => unreachable!(),
        }
    }
    #[doc = "Weakest drive strength (~5 mA)."]
    #[inline(always)]
    pub fn is_ma5(&self) -> bool {
        *self == DRIVE_STRENGTH::Ma5
    }
    #[doc = "Low drive strength (~10 mA)."]
    #[inline(always)]
    pub fn is_ma10(&self) -> bool {
        *self == DRIVE_STRENGTH::Ma10
    }
    #[doc = "Default drive strength (~20 mA)."]
    #[inline(always)]
    pub fn is_ma20(&self) -> bool {
        *self == DRIVE_STRENGTH::Ma20
    }
    #[doc = "Strongest drive strength (~40 mA)."]
    #[inline(always)]
    pub fn is_ma40(&self) -> bool {
        *self == DRIVE_STRENGTH::Ma40
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, DRIVE_STRENGTH, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Weakest drive strength (~5 mA)."]
    #[inline(always)]
    pub fn ma5(self) -> &'a mut REG::W {
        self.variant(DRIVE_STRENGTH::Ma5)
    }
    #[doc = "Low drive strength (~10 mA)."]
    #[inline(always)]
    pub fn ma10(self) -> &'a mut REG::W {
        self.variant(DRIVE_STRENGTH::Ma10)
    }
    #[doc = "Default drive strength (~20 mA)."]
    #[inline(always)]
    pub fn ma20(self) -> &'a mut REG::W {
        self.variant(DRIVE_STRENGTH::Ma20)
    }
    #[doc = "Strongest drive strength (~40 mA)."]
    #[inline(always)]
    pub fn ma40(self) -> &'a mut REG::W {
        self.variant(DRIVE_STRENGTH::Ma40)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 10 - Power on DAC1. Usually we need to tristate PDAC1 if we power on the DAC i.e. IE=0 OE=0 RDE=0 RUE=0"]
    #[inline(always)]
    pub fn dac_xpd_force(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - the input enable of the pad"]
    #[inline(always)]
    pub fn fun_ie(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - the output enable of the pad in sleep status"]
    #[inline(always)]
    pub fn slp_oe(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - the input enable of the pad in sleep status"]
    #[inline(always)]
    pub fn slp_ie(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - the sleep status selection signal of the pad"]
    #[inline(always)]
    pub fn slp_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bits 15:16 - the functional selection signal of the pad"]
    #[inline(always)]
    pub fn fun_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 15) & 3) as u8)
    }
    #[doc = "Bit 17 - Ò1Ó select the digital function Ó0Óslection the rtc function"]
    #[inline(always)]
    pub fn mux_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Power on DAC1. Usually we need to tristate PDAC1 if we power on the DAC i.e. IE=0 OE=0 RDE=0 RUE=0"]
    #[inline(always)]
    pub fn xpd_dac(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bits 19:26 - PAD DAC1 control code."]
    #[inline(always)]
    pub fn dac(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 19) & 0xff) as u8)
    }
    #[doc = "Bit 27 - the pull up enable of the pad"]
    #[inline(always)]
    pub fn rue(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - the pull down enable of the pad"]
    #[inline(always)]
    pub fn rde(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - hold the current value of the output when setting the hold to Ò1Ó"]
    #[inline(always)]
    pub fn hold(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bits 30:31 - the driver strength of the pad"]
    #[inline(always)]
    pub fn drv(&self) -> crate::FieldReader<DRIVE_STRENGTH> {
        <crate::FieldReader<DRIVE_STRENGTH>>::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 10 - Power on DAC1. Usually we need to tristate PDAC1 if we power on the DAC i.e. IE=0 OE=0 RDE=0 RUE=0"]
    #[inline(always)]
    pub fn dac_xpd_force(&mut self) -> crate::BitWriter<'_, PAD_DAC_SPEC> {
        <crate::BitWriter<'_, PAD_DAC_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - the input enable of the pad"]
    #[inline(always)]
    pub fn fun_ie(&mut self) -> crate::BitWriter<'_, PAD_DAC_SPEC> {
        <crate::BitWriter<'_, PAD_DAC_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - the output enable of the pad in sleep status"]
    #[inline(always)]
    pub fn slp_oe(&mut self) -> crate::BitWriter<'_, PAD_DAC_SPEC> {
        <crate::BitWriter<'_, PAD_DAC_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - the input enable of the pad in sleep status"]
    #[inline(always)]
    pub fn slp_ie(&mut self) -> crate::BitWriter<'_, PAD_DAC_SPEC> {
        <crate::BitWriter<'_, PAD_DAC_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - the sleep status selection signal of the pad"]
    #[inline(always)]
    pub fn slp_sel(&mut self) -> crate::BitWriter<'_, PAD_DAC_SPEC> {
        <crate::BitWriter<'_, PAD_DAC_SPEC>>::new(self, 14)
    }
    #[doc = "Bits 15:16 - the functional selection signal of the pad"]
    #[inline(always)]
    pub fn fun_sel(&mut self) -> crate::FieldWriter<'_, PAD_DAC_SPEC, 2> {
        <crate::FieldWriter<'_, PAD_DAC_SPEC, 2>>::new(self, 15)
    }
    #[doc = "Bit 17 - Ò1Ó select the digital function Ó0Óslection the rtc function"]
    #[inline(always)]
    pub fn mux_sel(&mut self) -> crate::BitWriter<'_, PAD_DAC_SPEC> {
        <crate::BitWriter<'_, PAD_DAC_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - Power on DAC1. Usually we need to tristate PDAC1 if we power on the DAC i.e. IE=0 OE=0 RDE=0 RUE=0"]
    #[inline(always)]
    pub fn xpd_dac(&mut self) -> crate::BitWriter<'_, PAD_DAC_SPEC> {
        <crate::BitWriter<'_, PAD_DAC_SPEC>>::new(self, 18)
    }
    #[doc = "Bits 19:26 - PAD DAC1 control code."]
    #[inline(always)]
    pub fn dac(&mut self) -> crate::FieldWriter<'_, PAD_DAC_SPEC, 8> {
        <crate::FieldWriter<'_, PAD_DAC_SPEC, 8>>::new(self, 19)
    }
    #[doc = "Bit 27 - the pull up enable of the pad"]
    #[inline(always)]
    pub fn rue(&mut self) -> crate::BitWriter<'_, PAD_DAC_SPEC> {
        <crate::BitWriter<'_, PAD_DAC_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - the pull down enable of the pad"]
    #[inline(always)]
    pub fn rde(&mut self) -> crate::BitWriter<'_, PAD_DAC_SPEC> {
        <crate::BitWriter<'_, PAD_DAC_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - hold the current value of the output when setting the hold to Ò1Ó"]
    #[inline(always)]
    pub fn hold(&mut self) -> crate::BitWriter<'_, PAD_DAC_SPEC> {
        <crate::BitWriter<'_, PAD_DAC_SPEC>>::new(self, 29)
    }
    #[doc = "Bits 30:31 - the driver strength of the pad"]
    #[inline(always)]
    pub fn drv(&mut self) -> crate::FieldWriter<'_, PAD_DAC_SPEC, 2, DRIVE_STRENGTH, crate::Safe> {
        <crate::FieldWriter<'_, PAD_DAC_SPEC, 2, DRIVE_STRENGTH, crate::Safe>>::new(self, 30)
    }
}
#[doc = "`PAD_DAC%s` register"]
pub struct PAD_DAC_SPEC;
unsafe impl crate::RegisterSpec for PAD_DAC_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x8000_0000;
}
