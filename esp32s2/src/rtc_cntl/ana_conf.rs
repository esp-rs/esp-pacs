#[doc = "Register `ANA_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ANA_CONF` writer"]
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
    #[doc = "Bit 18 - SLEEP_I2CPOR force pd"]
    #[inline(always)]
    pub fn i2c_reset_por_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - SLEEP_I2CPOR force pu"]
    #[inline(always)]
    pub fn i2c_reset_por_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Set this bit to enable a reset when the system detects a glitch."]
    #[inline(always)]
    pub fn glitch_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Sets this bit to FPD the SAR_I2C."]
    #[inline(always)]
    pub fn sar_i2c_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Sets this bit to FPU the SAR_I2C."]
    #[inline(always)]
    pub fn sar_i2c_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Sets this bit to FPD the PLLA."]
    #[inline(always)]
    pub fn plla_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - Sets this bit to FPU the PLLA."]
    #[inline(always)]
    pub fn plla_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - start BBPLL calibration during sleep"]
    #[inline(always)]
    pub fn bbpll_cal_slp_start(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - 1: PVTMON power up , otherwise power down"]
    #[inline(always)]
    pub fn pvtmon_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - 1: TXRF_I2C power up , otherwise power down"]
    #[inline(always)]
    pub fn txrf_i2c_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - 1: RFRX_PBUS power up , otherwise power down"]
    #[inline(always)]
    pub fn rfrx_pbus_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 30 - 1: CKGEN_I2C power up , otherwise power down"]
    #[inline(always)]
    pub fn ckgen_i2c_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - 1. PLL_I2C power up ,otherwise power down"]
    #[inline(always)]
    pub fn pll_i2c_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 18 - SLEEP_I2CPOR force pd"]
    #[inline(always)]
    pub fn i2c_reset_por_force_pd(&mut self) -> crate::BitWriter<'_, ANA_CONF_SPEC> {
        <crate::BitWriter<'_, ANA_CONF_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - SLEEP_I2CPOR force pu"]
    #[inline(always)]
    pub fn i2c_reset_por_force_pu(&mut self) -> crate::BitWriter<'_, ANA_CONF_SPEC> {
        <crate::BitWriter<'_, ANA_CONF_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Set this bit to enable a reset when the system detects a glitch."]
    #[inline(always)]
    pub fn glitch_rst_en(&mut self) -> crate::BitWriter<'_, ANA_CONF_SPEC> {
        <crate::BitWriter<'_, ANA_CONF_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Sets this bit to FPD the SAR_I2C."]
    #[inline(always)]
    pub fn sar_i2c_force_pd(&mut self) -> crate::BitWriter<'_, ANA_CONF_SPEC> {
        <crate::BitWriter<'_, ANA_CONF_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - Sets this bit to FPU the SAR_I2C."]
    #[inline(always)]
    pub fn sar_i2c_force_pu(&mut self) -> crate::BitWriter<'_, ANA_CONF_SPEC> {
        <crate::BitWriter<'_, ANA_CONF_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - Sets this bit to FPD the PLLA."]
    #[inline(always)]
    pub fn plla_force_pd(&mut self) -> crate::BitWriter<'_, ANA_CONF_SPEC> {
        <crate::BitWriter<'_, ANA_CONF_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - Sets this bit to FPU the PLLA."]
    #[inline(always)]
    pub fn plla_force_pu(&mut self) -> crate::BitWriter<'_, ANA_CONF_SPEC> {
        <crate::BitWriter<'_, ANA_CONF_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - start BBPLL calibration during sleep"]
    #[inline(always)]
    pub fn bbpll_cal_slp_start(&mut self) -> crate::BitWriter<'_, ANA_CONF_SPEC> {
        <crate::BitWriter<'_, ANA_CONF_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - 1: PVTMON power up , otherwise power down"]
    #[inline(always)]
    pub fn pvtmon_pu(&mut self) -> crate::BitWriter<'_, ANA_CONF_SPEC> {
        <crate::BitWriter<'_, ANA_CONF_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - 1: TXRF_I2C power up , otherwise power down"]
    #[inline(always)]
    pub fn txrf_i2c_pu(&mut self) -> crate::BitWriter<'_, ANA_CONF_SPEC> {
        <crate::BitWriter<'_, ANA_CONF_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - 1: RFRX_PBUS power up , otherwise power down"]
    #[inline(always)]
    pub fn rfrx_pbus_pu(&mut self) -> crate::BitWriter<'_, ANA_CONF_SPEC> {
        <crate::BitWriter<'_, ANA_CONF_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 30 - 1: CKGEN_I2C power up , otherwise power down"]
    #[inline(always)]
    pub fn ckgen_i2c_pu(&mut self) -> crate::BitWriter<'_, ANA_CONF_SPEC> {
        <crate::BitWriter<'_, ANA_CONF_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - 1. PLL_I2C power up ,otherwise power down"]
    #[inline(always)]
    pub fn pll_i2c_pu(&mut self) -> crate::BitWriter<'_, ANA_CONF_SPEC> {
        <crate::BitWriter<'_, ANA_CONF_SPEC>>::new(self, 31)
    }
}
#[doc = "`ANA_CONF` register"]
pub struct ANA_CONF_SPEC;
unsafe impl crate::RegisterSpec for ANA_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x00a4_0000;
}
