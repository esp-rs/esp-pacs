#[doc = "Register `GPIO%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `GPIO%s` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures the drive strength of GPIO%s during sleep mode. \\\\ 0: ~5 mA\\\\ 1: ~10 mA\\\\ 2: ~20 mA\\\\ 3: ~40 mA\\\\\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum DRIVE_STRENGTH {
    #[doc = "0: ~5 mA drive strength."]
    Ma5  = 0,
    #[doc = "1: ~10 mA drive strength."]
    Ma10 = 1,
    #[doc = "2: ~20 mA drive strength."]
    Ma20 = 2,
    #[doc = "3: ~40 mA drive strength."]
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
    #[doc = "~5 mA drive strength."]
    #[inline(always)]
    pub fn is_ma5(&self) -> bool {
        *self == DRIVE_STRENGTH::Ma5
    }
    #[doc = "~10 mA drive strength."]
    #[inline(always)]
    pub fn is_ma10(&self) -> bool {
        *self == DRIVE_STRENGTH::Ma10
    }
    #[doc = "~20 mA drive strength."]
    #[inline(always)]
    pub fn is_ma20(&self) -> bool {
        *self == DRIVE_STRENGTH::Ma20
    }
    #[doc = "~40 mA drive strength."]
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
    #[doc = "~5 mA drive strength."]
    #[inline(always)]
    pub fn ma5(self) -> &'a mut REG::W {
        self.variant(DRIVE_STRENGTH::Ma5)
    }
    #[doc = "~10 mA drive strength."]
    #[inline(always)]
    pub fn ma10(self) -> &'a mut REG::W {
        self.variant(DRIVE_STRENGTH::Ma10)
    }
    #[doc = "~20 mA drive strength."]
    #[inline(always)]
    pub fn ma20(self) -> &'a mut REG::W {
        self.variant(DRIVE_STRENGTH::Ma20)
    }
    #[doc = "~40 mA drive strength."]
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
    #[doc = "Bit 0 - Configures whether or not to enable the output of GPIO%s during sleep mode.\\\\ 0: Not enable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn mcu_oe(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configures whether or not to enable the sleep mode for GPIO%s.\\\\ 0: Not enable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn slp_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Configures whether or not to enable the pull-down resistor of GPIO%s during sleep mode. \\\\ 0: Not enable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn mcu_wpd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Configures whether or not to enable the pull-up resistor of GPIO%s during sleep mode.\\\\ 0: Not enable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn mcu_wpu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Configures whether or not to enable the input of GPIO%s during sleep mode.\\\\ 0: Not enable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn mcu_ie(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 5:6 - Configures the drive strength of GPIO%s during sleep mode. \\\\ 0: ~5 mA\\\\ 1: ~10 mA\\\\ 2: ~20 mA\\\\ 3: ~40 mA\\\\"]
    #[inline(always)]
    pub fn mcu_drv(&self) -> crate::FieldReader<DRIVE_STRENGTH> {
        <crate::FieldReader<DRIVE_STRENGTH>>::new(((self.bits >> 5) & 3) as u8)
    }
    #[doc = "Bit 7 - Configures whether or not to enable the pull-down resistor of GPIO%s in normal execution mode.\\\\ 0: Not enable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn fun_wpd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Configures whether or not to enable the pull-up resistor of GPIO%s in normal execution mode.\\\\ 0: Not enable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn fun_wpu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Configures whether or not to enable the input of GPIO%s in normal execution mode.\\\\ 0: Not enable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn fun_ie(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bits 10:11 - Configures the drive strength of GPIO%s in normal execution mode.\\\\ 0: ~5 mA\\\\ 1: ~10 mA\\\\ 2: ~20 mA\\\\ 3: ~40 mA\\\\"]
    #[inline(always)]
    pub fn fun_drv(&self) -> crate::FieldReader<DRIVE_STRENGTH> {
        <crate::FieldReader<DRIVE_STRENGTH>>::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 12:14 - Configures to select the LP IO MUX function for GPIO%s in normal execution mode.\\\\ 0: Select Function 0\\\\ 1: Select Function 1\\\\ ......\\\\"]
    #[inline(always)]
    pub fn mcu_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 7) as u8)
    }
    #[doc = "Bit 15 - Configures whether or not to enable filter for pin input signals.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn filter_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Configures whether or not to enable the hysteresis function of the pin when IO_MUX_GPIO%s_HYS_SEL is set to 1.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn hys_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Configures to choose the signal for enabling the hysteresis function for GPIO%s. \\\\ 0: Choose the output enable signal of eFuse\\\\ 1: Choose the output enable signal of IO_MUX_GPIO%s_HYS_EN\\\\"]
    #[inline(always)]
    pub fn hys_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether or not to enable the output of GPIO%s during sleep mode.\\\\ 0: Not enable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn mcu_oe(&mut self) -> crate::BitWriter<'_, GPIO_SPEC> {
        <crate::BitWriter<'_, GPIO_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures whether or not to enable the sleep mode for GPIO%s.\\\\ 0: Not enable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn slp_sel(&mut self) -> crate::BitWriter<'_, GPIO_SPEC> {
        <crate::BitWriter<'_, GPIO_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures whether or not to enable the pull-down resistor of GPIO%s during sleep mode. \\\\ 0: Not enable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn mcu_wpd(&mut self) -> crate::BitWriter<'_, GPIO_SPEC> {
        <crate::BitWriter<'_, GPIO_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configures whether or not to enable the pull-up resistor of GPIO%s during sleep mode.\\\\ 0: Not enable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn mcu_wpu(&mut self) -> crate::BitWriter<'_, GPIO_SPEC> {
        <crate::BitWriter<'_, GPIO_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Configures whether or not to enable the input of GPIO%s during sleep mode.\\\\ 0: Not enable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn mcu_ie(&mut self) -> crate::BitWriter<'_, GPIO_SPEC> {
        <crate::BitWriter<'_, GPIO_SPEC>>::new(self, 4)
    }
    #[doc = "Bits 5:6 - Configures the drive strength of GPIO%s during sleep mode. \\\\ 0: ~5 mA\\\\ 1: ~10 mA\\\\ 2: ~20 mA\\\\ 3: ~40 mA\\\\"]
    #[inline(always)]
    pub fn mcu_drv(&mut self) -> crate::FieldWriter<'_, GPIO_SPEC, 2, DRIVE_STRENGTH, crate::Safe> {
        <crate::FieldWriter<'_, GPIO_SPEC, 2, DRIVE_STRENGTH, crate::Safe>>::new(self, 5)
    }
    #[doc = "Bit 7 - Configures whether or not to enable the pull-down resistor of GPIO%s in normal execution mode.\\\\ 0: Not enable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn fun_wpd(&mut self) -> crate::BitWriter<'_, GPIO_SPEC> {
        <crate::BitWriter<'_, GPIO_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Configures whether or not to enable the pull-up resistor of GPIO%s in normal execution mode.\\\\ 0: Not enable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn fun_wpu(&mut self) -> crate::BitWriter<'_, GPIO_SPEC> {
        <crate::BitWriter<'_, GPIO_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Configures whether or not to enable the input of GPIO%s in normal execution mode.\\\\ 0: Not enable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn fun_ie(&mut self) -> crate::BitWriter<'_, GPIO_SPEC> {
        <crate::BitWriter<'_, GPIO_SPEC>>::new(self, 9)
    }
    #[doc = "Bits 10:11 - Configures the drive strength of GPIO%s in normal execution mode.\\\\ 0: ~5 mA\\\\ 1: ~10 mA\\\\ 2: ~20 mA\\\\ 3: ~40 mA\\\\"]
    #[inline(always)]
    pub fn fun_drv(&mut self) -> crate::FieldWriter<'_, GPIO_SPEC, 2, DRIVE_STRENGTH, crate::Safe> {
        <crate::FieldWriter<'_, GPIO_SPEC, 2, DRIVE_STRENGTH, crate::Safe>>::new(self, 10)
    }
    #[doc = "Bits 12:14 - Configures to select the LP IO MUX function for GPIO%s in normal execution mode.\\\\ 0: Select Function 0\\\\ 1: Select Function 1\\\\ ......\\\\"]
    #[inline(always)]
    pub fn mcu_sel(&mut self) -> crate::FieldWriter<'_, GPIO_SPEC, 3> {
        <crate::FieldWriter<'_, GPIO_SPEC, 3>>::new(self, 12)
    }
    #[doc = "Bit 15 - Configures whether or not to enable filter for pin input signals.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn filter_en(&mut self) -> crate::BitWriter<'_, GPIO_SPEC> {
        <crate::BitWriter<'_, GPIO_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - Configures whether or not to enable the hysteresis function of the pin when IO_MUX_GPIO%s_HYS_SEL is set to 1.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn hys_en(&mut self) -> crate::BitWriter<'_, GPIO_SPEC> {
        <crate::BitWriter<'_, GPIO_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Configures to choose the signal for enabling the hysteresis function for GPIO%s. \\\\ 0: Choose the output enable signal of eFuse\\\\ 1: Choose the output enable signal of IO_MUX_GPIO%s_HYS_EN\\\\"]
    #[inline(always)]
    pub fn hys_sel(&mut self) -> crate::BitWriter<'_, GPIO_SPEC> {
        <crate::BitWriter<'_, GPIO_SPEC>>::new(self, 17)
    }
}
#[doc = "`GPIO%s` register"]
pub struct GPIO_SPEC;
unsafe impl crate::RegisterSpec for GPIO_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1800;
}
