#[doc = "Register `XTAL_32K_PAD` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `XTAL_32K_PAD` writer"]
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
    #[doc = "Bits 1:2 - 32K XTAL self-bias reference control."]
    #[inline(always)]
    pub fn dbias_xtal_32k(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 3) as u8)
    }
    #[doc = "Bits 3:4 - 32K XTAL resistor bias control."]
    #[inline(always)]
    pub fn dres_xtal_32k(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 3) as u8)
    }
    #[doc = "Bit 5 - the input enable of the pad"]
    #[inline(always)]
    pub fn x32p_fun_ie(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - the output enable of the pad in sleep status"]
    #[inline(always)]
    pub fn x32p_slp_oe(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - the input enable of the pad in sleep status"]
    #[inline(always)]
    pub fn x32p_slp_ie(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - the sleep status selection signal of the pad"]
    #[inline(always)]
    pub fn x32p_slp_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bits 9:10 - the functional selection signal of the pad"]
    #[inline(always)]
    pub fn x32p_fun_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 3) as u8)
    }
    #[doc = "Bit 11 - the input enable of the pad"]
    #[inline(always)]
    pub fn x32n_fun_ie(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - the output enable of the pad in sleep status"]
    #[inline(always)]
    pub fn x32n_slp_oe(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - the input enable of the pad in sleep status"]
    #[inline(always)]
    pub fn x32n_slp_ie(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - the sleep status selection signal of the pad"]
    #[inline(always)]
    pub fn x32n_slp_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bits 15:16 - the functional selection signal of the pad"]
    #[inline(always)]
    pub fn x32n_fun_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 15) & 3) as u8)
    }
    #[doc = "Bit 17 - Ò1Ó select the digital function Ó0Óslection the rtc function"]
    #[inline(always)]
    pub fn x32p_mux_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Ò1Ó select the digital function Ó0Óslection the rtc function"]
    #[inline(always)]
    pub fn x32n_mux_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Power up 32kHz crystal oscillator"]
    #[inline(always)]
    pub fn xpd_xtal_32k(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bits 20:21 - 32K XTAL bias current DAC."]
    #[inline(always)]
    pub fn dac_xtal_32k(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bit 22 - the pull up enable of the pad"]
    #[inline(always)]
    pub fn x32p_rue(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - the pull down enable of the pad"]
    #[inline(always)]
    pub fn x32p_rde(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - hold the current value of the output when setting the hold to Ò1Ó"]
    #[inline(always)]
    pub fn x32p_hold(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bits 25:26 - the driver strength of the pad"]
    #[inline(always)]
    pub fn x32p_drv(&self) -> crate::FieldReader<DRIVE_STRENGTH> {
        <crate::FieldReader<DRIVE_STRENGTH>>::new(((self.bits >> 25) & 3) as u8)
    }
    #[doc = "Bit 27 - the pull up enable of the pad"]
    #[inline(always)]
    pub fn x32n_rue(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - the pull down enable of the pad"]
    #[inline(always)]
    pub fn x32n_rde(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - hold the current value of the output when setting the hold to Ò1Ó"]
    #[inline(always)]
    pub fn x32n_hold(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bits 30:31 - the driver strength of the pad"]
    #[inline(always)]
    pub fn x32n_drv(&self) -> crate::FieldReader<DRIVE_STRENGTH> {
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
    #[doc = "Bits 1:2 - 32K XTAL self-bias reference control."]
    #[inline(always)]
    pub fn dbias_xtal_32k(&mut self) -> crate::FieldWriter<'_, XTAL_32K_PAD_SPEC, 2> {
        <crate::FieldWriter<'_, XTAL_32K_PAD_SPEC, 2>>::new(self, 1)
    }
    #[doc = "Bits 3:4 - 32K XTAL resistor bias control."]
    #[inline(always)]
    pub fn dres_xtal_32k(&mut self) -> crate::FieldWriter<'_, XTAL_32K_PAD_SPEC, 2> {
        <crate::FieldWriter<'_, XTAL_32K_PAD_SPEC, 2>>::new(self, 3)
    }
    #[doc = "Bit 5 - the input enable of the pad"]
    #[inline(always)]
    pub fn x32p_fun_ie(&mut self) -> crate::BitWriter<'_, XTAL_32K_PAD_SPEC> {
        <crate::BitWriter<'_, XTAL_32K_PAD_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - the output enable of the pad in sleep status"]
    #[inline(always)]
    pub fn x32p_slp_oe(&mut self) -> crate::BitWriter<'_, XTAL_32K_PAD_SPEC> {
        <crate::BitWriter<'_, XTAL_32K_PAD_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - the input enable of the pad in sleep status"]
    #[inline(always)]
    pub fn x32p_slp_ie(&mut self) -> crate::BitWriter<'_, XTAL_32K_PAD_SPEC> {
        <crate::BitWriter<'_, XTAL_32K_PAD_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - the sleep status selection signal of the pad"]
    #[inline(always)]
    pub fn x32p_slp_sel(&mut self) -> crate::BitWriter<'_, XTAL_32K_PAD_SPEC> {
        <crate::BitWriter<'_, XTAL_32K_PAD_SPEC>>::new(self, 8)
    }
    #[doc = "Bits 9:10 - the functional selection signal of the pad"]
    #[inline(always)]
    pub fn x32p_fun_sel(&mut self) -> crate::FieldWriter<'_, XTAL_32K_PAD_SPEC, 2> {
        <crate::FieldWriter<'_, XTAL_32K_PAD_SPEC, 2>>::new(self, 9)
    }
    #[doc = "Bit 11 - the input enable of the pad"]
    #[inline(always)]
    pub fn x32n_fun_ie(&mut self) -> crate::BitWriter<'_, XTAL_32K_PAD_SPEC> {
        <crate::BitWriter<'_, XTAL_32K_PAD_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - the output enable of the pad in sleep status"]
    #[inline(always)]
    pub fn x32n_slp_oe(&mut self) -> crate::BitWriter<'_, XTAL_32K_PAD_SPEC> {
        <crate::BitWriter<'_, XTAL_32K_PAD_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - the input enable of the pad in sleep status"]
    #[inline(always)]
    pub fn x32n_slp_ie(&mut self) -> crate::BitWriter<'_, XTAL_32K_PAD_SPEC> {
        <crate::BitWriter<'_, XTAL_32K_PAD_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - the sleep status selection signal of the pad"]
    #[inline(always)]
    pub fn x32n_slp_sel(&mut self) -> crate::BitWriter<'_, XTAL_32K_PAD_SPEC> {
        <crate::BitWriter<'_, XTAL_32K_PAD_SPEC>>::new(self, 14)
    }
    #[doc = "Bits 15:16 - the functional selection signal of the pad"]
    #[inline(always)]
    pub fn x32n_fun_sel(&mut self) -> crate::FieldWriter<'_, XTAL_32K_PAD_SPEC, 2> {
        <crate::FieldWriter<'_, XTAL_32K_PAD_SPEC, 2>>::new(self, 15)
    }
    #[doc = "Bit 17 - Ò1Ó select the digital function Ó0Óslection the rtc function"]
    #[inline(always)]
    pub fn x32p_mux_sel(&mut self) -> crate::BitWriter<'_, XTAL_32K_PAD_SPEC> {
        <crate::BitWriter<'_, XTAL_32K_PAD_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - Ò1Ó select the digital function Ó0Óslection the rtc function"]
    #[inline(always)]
    pub fn x32n_mux_sel(&mut self) -> crate::BitWriter<'_, XTAL_32K_PAD_SPEC> {
        <crate::BitWriter<'_, XTAL_32K_PAD_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Power up 32kHz crystal oscillator"]
    #[inline(always)]
    pub fn xpd_xtal_32k(&mut self) -> crate::BitWriter<'_, XTAL_32K_PAD_SPEC> {
        <crate::BitWriter<'_, XTAL_32K_PAD_SPEC>>::new(self, 19)
    }
    #[doc = "Bits 20:21 - 32K XTAL bias current DAC."]
    #[inline(always)]
    pub fn dac_xtal_32k(&mut self) -> crate::FieldWriter<'_, XTAL_32K_PAD_SPEC, 2> {
        <crate::FieldWriter<'_, XTAL_32K_PAD_SPEC, 2>>::new(self, 20)
    }
    #[doc = "Bit 22 - the pull up enable of the pad"]
    #[inline(always)]
    pub fn x32p_rue(&mut self) -> crate::BitWriter<'_, XTAL_32K_PAD_SPEC> {
        <crate::BitWriter<'_, XTAL_32K_PAD_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - the pull down enable of the pad"]
    #[inline(always)]
    pub fn x32p_rde(&mut self) -> crate::BitWriter<'_, XTAL_32K_PAD_SPEC> {
        <crate::BitWriter<'_, XTAL_32K_PAD_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - hold the current value of the output when setting the hold to Ò1Ó"]
    #[inline(always)]
    pub fn x32p_hold(&mut self) -> crate::BitWriter<'_, XTAL_32K_PAD_SPEC> {
        <crate::BitWriter<'_, XTAL_32K_PAD_SPEC>>::new(self, 24)
    }
    #[doc = "Bits 25:26 - the driver strength of the pad"]
    #[inline(always)]
    pub fn x32p_drv(
        &mut self,
    ) -> crate::FieldWriter<'_, XTAL_32K_PAD_SPEC, 2, DRIVE_STRENGTH, crate::Safe> {
        <crate::FieldWriter<'_, XTAL_32K_PAD_SPEC, 2, DRIVE_STRENGTH, crate::Safe>>::new(self, 25)
    }
    #[doc = "Bit 27 - the pull up enable of the pad"]
    #[inline(always)]
    pub fn x32n_rue(&mut self) -> crate::BitWriter<'_, XTAL_32K_PAD_SPEC> {
        <crate::BitWriter<'_, XTAL_32K_PAD_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - the pull down enable of the pad"]
    #[inline(always)]
    pub fn x32n_rde(&mut self) -> crate::BitWriter<'_, XTAL_32K_PAD_SPEC> {
        <crate::BitWriter<'_, XTAL_32K_PAD_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - hold the current value of the output when setting the hold to Ò1Ó"]
    #[inline(always)]
    pub fn x32n_hold(&mut self) -> crate::BitWriter<'_, XTAL_32K_PAD_SPEC> {
        <crate::BitWriter<'_, XTAL_32K_PAD_SPEC>>::new(self, 29)
    }
    #[doc = "Bits 30:31 - the driver strength of the pad"]
    #[inline(always)]
    pub fn x32n_drv(
        &mut self,
    ) -> crate::FieldWriter<'_, XTAL_32K_PAD_SPEC, 2, DRIVE_STRENGTH, crate::Safe> {
        <crate::FieldWriter<'_, XTAL_32K_PAD_SPEC, 2, DRIVE_STRENGTH, crate::Safe>>::new(self, 30)
    }
}
#[doc = "`XTAL_32K_PAD` register"]
pub struct XTAL_32K_PAD_SPEC;
unsafe impl crate::RegisterSpec for XTAL_32K_PAD_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x8410_0010;
}
