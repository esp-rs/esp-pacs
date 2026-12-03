#[doc = "Register `GMAC_PHY_RXD2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `GMAC_PHY_RXD2` writer"]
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
    #[doc = "Bit 0 - Configures whether or not to enter sleep mode for GMAC_PHY_RXD2.\\\\ 0: Not enter\\\\ 1: Enter\\\\"]
    #[inline(always)]
    pub fn slp_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configure whether or not to enable pull-down resistor of GMAC_PHY_RXD2 in sleep mode.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn mcu_wpd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Configures whether or not to enable pull-up resistor of GMAC_PHY_RXD2 during sleep mode. \\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn mcu_wpu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Configures whether or not to enable the input of GMAC_PHY_RXD2 during sleep mode.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn mcu_ie(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:5 - Configures the drive strength of GMAC_PHY_RXD2 during sleep mode. \\\\ 0: ~5 mA\\\\ 1: ~10 mA\\\\ 2: ~20 mA\\\\ 3: ~40 mA\\\\"]
    #[inline(always)]
    pub fn mcu_drv(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bit 6 - Configures whether or not to enable pull-down resistor of GMAC_PHY_RXD2.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn fun_wpd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Configures whether or not enable pull-up resistor of GMAC_PHY_RXD2.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn fun_wpu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Configures whether or not to enable input of GMAC_PHY_RXD2.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn fun_ie(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bits 9:10 - Configures the drive strength of GMAC_PHY_RXD2. \\\\ 0: ~5 mA\\\\ 1: ~10 mA\\\\ 2: ~20 mA\\\\ 3: ~40 mA\\\\"]
    #[inline(always)]
    pub fn fun_drv(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 3) as u8)
    }
    #[doc = "Bit 11 - Configures whether or not to enable the hysteresis function of the pin when CNNT_IO_MUX_GMAC_PHY_RXD2_HYS_SEL is set to 1.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn hys_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Configures to choose the signal for enabling the hysteresis function for GMAC_PHY_RXD2. \\\\ 0: Choose the output enable signal of eFuse\\\\ 1: Choose the output enable signal of CNNT_IO_MUX_GMAC_PHY_RXD2_HYS_EN\\\\"]
    #[inline(always)]
    pub fn hys_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether or not to enter sleep mode for GMAC_PHY_RXD2.\\\\ 0: Not enter\\\\ 1: Enter\\\\"]
    #[inline(always)]
    pub fn slp_sel(&mut self) -> crate::BitWriter<'_, GMAC_PHY_RXD2_SPEC> {
        <crate::BitWriter<'_, GMAC_PHY_RXD2_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configure whether or not to enable pull-down resistor of GMAC_PHY_RXD2 in sleep mode.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn mcu_wpd(&mut self) -> crate::BitWriter<'_, GMAC_PHY_RXD2_SPEC> {
        <crate::BitWriter<'_, GMAC_PHY_RXD2_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures whether or not to enable pull-up resistor of GMAC_PHY_RXD2 during sleep mode. \\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn mcu_wpu(&mut self) -> crate::BitWriter<'_, GMAC_PHY_RXD2_SPEC> {
        <crate::BitWriter<'_, GMAC_PHY_RXD2_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configures whether or not to enable the input of GMAC_PHY_RXD2 during sleep mode.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn mcu_ie(&mut self) -> crate::BitWriter<'_, GMAC_PHY_RXD2_SPEC> {
        <crate::BitWriter<'_, GMAC_PHY_RXD2_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 4:5 - Configures the drive strength of GMAC_PHY_RXD2 during sleep mode. \\\\ 0: ~5 mA\\\\ 1: ~10 mA\\\\ 2: ~20 mA\\\\ 3: ~40 mA\\\\"]
    #[inline(always)]
    pub fn mcu_drv(&mut self) -> crate::FieldWriter<'_, GMAC_PHY_RXD2_SPEC, 2> {
        <crate::FieldWriter<'_, GMAC_PHY_RXD2_SPEC, 2>>::new(self, 4)
    }
    #[doc = "Bit 6 - Configures whether or not to enable pull-down resistor of GMAC_PHY_RXD2.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn fun_wpd(&mut self) -> crate::BitWriter<'_, GMAC_PHY_RXD2_SPEC> {
        <crate::BitWriter<'_, GMAC_PHY_RXD2_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Configures whether or not enable pull-up resistor of GMAC_PHY_RXD2.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn fun_wpu(&mut self) -> crate::BitWriter<'_, GMAC_PHY_RXD2_SPEC> {
        <crate::BitWriter<'_, GMAC_PHY_RXD2_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Configures whether or not to enable input of GMAC_PHY_RXD2.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn fun_ie(&mut self) -> crate::BitWriter<'_, GMAC_PHY_RXD2_SPEC> {
        <crate::BitWriter<'_, GMAC_PHY_RXD2_SPEC>>::new(self, 8)
    }
    #[doc = "Bits 9:10 - Configures the drive strength of GMAC_PHY_RXD2. \\\\ 0: ~5 mA\\\\ 1: ~10 mA\\\\ 2: ~20 mA\\\\ 3: ~40 mA\\\\"]
    #[inline(always)]
    pub fn fun_drv(&mut self) -> crate::FieldWriter<'_, GMAC_PHY_RXD2_SPEC, 2> {
        <crate::FieldWriter<'_, GMAC_PHY_RXD2_SPEC, 2>>::new(self, 9)
    }
    #[doc = "Bit 11 - Configures whether or not to enable the hysteresis function of the pin when CNNT_IO_MUX_GMAC_PHY_RXD2_HYS_SEL is set to 1.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn hys_en(&mut self) -> crate::BitWriter<'_, GMAC_PHY_RXD2_SPEC> {
        <crate::BitWriter<'_, GMAC_PHY_RXD2_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Configures to choose the signal for enabling the hysteresis function for GMAC_PHY_RXD2. \\\\ 0: Choose the output enable signal of eFuse\\\\ 1: Choose the output enable signal of CNNT_IO_MUX_GMAC_PHY_RXD2_HYS_EN\\\\"]
    #[inline(always)]
    pub fn hys_sel(&mut self) -> crate::BitWriter<'_, GMAC_PHY_RXD2_SPEC> {
        <crate::BitWriter<'_, GMAC_PHY_RXD2_SPEC>>::new(self, 12)
    }
}
#[doc = "`GMAC_PHY_RXD2` register"]
pub struct GMAC_PHY_RXD2_SPEC;
unsafe impl crate::RegisterSpec for GMAC_PHY_RXD2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0528;
}
