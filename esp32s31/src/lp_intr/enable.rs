#[doc = "Register `ENABLE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ENABLE` writer"]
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
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn lp_dac_intr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn lp_sw_invalid_sleep_intr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn lp_ahb_pdma_out_ch1_intr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn lp_ahb_pdma_out_ch0_intr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn lp_ahb_pdma_in_ch1_intr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn lp_ahb_pdma_in_ch0_intr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn lp_peri_pms_intr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn lp_peri_timeout_intr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn lp_trng_intr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn lp_huk_intr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn sysreg_intr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn lp_sw_intr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn lp_efuse_intr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn lp_uart_intr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn lp_tsens_intr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn lp_touch_intr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn lp_spi_intr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn lp_i2c_intr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn lp_gpio_intr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn lp_adc_intr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn anaperi_intr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn pmu_reg_1_intr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn pmu_reg_0_intr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn mb_lp_intr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn mb_hp_intr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn lp_timer_reg_1_intr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn lp_timer_reg_0_intr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn lp_wdt_intr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn apm_intr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn hp_intr_en(&self) -> crate::BitReader {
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
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn lp_dac_intr_en(&mut self) -> crate::BitWriter<'_, ENABLE_SPEC> {
        <crate::BitWriter<'_, ENABLE_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn lp_sw_invalid_sleep_intr_en(&mut self) -> crate::BitWriter<'_, ENABLE_SPEC> {
        <crate::BitWriter<'_, ENABLE_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn lp_ahb_pdma_out_ch1_intr_en(&mut self) -> crate::BitWriter<'_, ENABLE_SPEC> {
        <crate::BitWriter<'_, ENABLE_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn lp_ahb_pdma_out_ch0_intr_en(&mut self) -> crate::BitWriter<'_, ENABLE_SPEC> {
        <crate::BitWriter<'_, ENABLE_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn lp_ahb_pdma_in_ch1_intr_en(&mut self) -> crate::BitWriter<'_, ENABLE_SPEC> {
        <crate::BitWriter<'_, ENABLE_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn lp_ahb_pdma_in_ch0_intr_en(&mut self) -> crate::BitWriter<'_, ENABLE_SPEC> {
        <crate::BitWriter<'_, ENABLE_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn lp_peri_pms_intr_en(&mut self) -> crate::BitWriter<'_, ENABLE_SPEC> {
        <crate::BitWriter<'_, ENABLE_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn lp_peri_timeout_intr_en(&mut self) -> crate::BitWriter<'_, ENABLE_SPEC> {
        <crate::BitWriter<'_, ENABLE_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn lp_trng_intr_en(&mut self) -> crate::BitWriter<'_, ENABLE_SPEC> {
        <crate::BitWriter<'_, ENABLE_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn lp_huk_intr_en(&mut self) -> crate::BitWriter<'_, ENABLE_SPEC> {
        <crate::BitWriter<'_, ENABLE_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn sysreg_intr_en(&mut self) -> crate::BitWriter<'_, ENABLE_SPEC> {
        <crate::BitWriter<'_, ENABLE_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn lp_sw_intr_en(&mut self) -> crate::BitWriter<'_, ENABLE_SPEC> {
        <crate::BitWriter<'_, ENABLE_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn lp_efuse_intr_en(&mut self) -> crate::BitWriter<'_, ENABLE_SPEC> {
        <crate::BitWriter<'_, ENABLE_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn lp_uart_intr_en(&mut self) -> crate::BitWriter<'_, ENABLE_SPEC> {
        <crate::BitWriter<'_, ENABLE_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn lp_tsens_intr_en(&mut self) -> crate::BitWriter<'_, ENABLE_SPEC> {
        <crate::BitWriter<'_, ENABLE_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn lp_touch_intr_en(&mut self) -> crate::BitWriter<'_, ENABLE_SPEC> {
        <crate::BitWriter<'_, ENABLE_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn lp_spi_intr_en(&mut self) -> crate::BitWriter<'_, ENABLE_SPEC> {
        <crate::BitWriter<'_, ENABLE_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn lp_i2c_intr_en(&mut self) -> crate::BitWriter<'_, ENABLE_SPEC> {
        <crate::BitWriter<'_, ENABLE_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn lp_gpio_intr_en(&mut self) -> crate::BitWriter<'_, ENABLE_SPEC> {
        <crate::BitWriter<'_, ENABLE_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn lp_adc_intr_en(&mut self) -> crate::BitWriter<'_, ENABLE_SPEC> {
        <crate::BitWriter<'_, ENABLE_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn anaperi_intr_en(&mut self) -> crate::BitWriter<'_, ENABLE_SPEC> {
        <crate::BitWriter<'_, ENABLE_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn pmu_reg_1_intr_en(&mut self) -> crate::BitWriter<'_, ENABLE_SPEC> {
        <crate::BitWriter<'_, ENABLE_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn pmu_reg_0_intr_en(&mut self) -> crate::BitWriter<'_, ENABLE_SPEC> {
        <crate::BitWriter<'_, ENABLE_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn mb_lp_intr_en(&mut self) -> crate::BitWriter<'_, ENABLE_SPEC> {
        <crate::BitWriter<'_, ENABLE_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn mb_hp_intr_en(&mut self) -> crate::BitWriter<'_, ENABLE_SPEC> {
        <crate::BitWriter<'_, ENABLE_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn lp_timer_reg_1_intr_en(&mut self) -> crate::BitWriter<'_, ENABLE_SPEC> {
        <crate::BitWriter<'_, ENABLE_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn lp_timer_reg_0_intr_en(&mut self) -> crate::BitWriter<'_, ENABLE_SPEC> {
        <crate::BitWriter<'_, ENABLE_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn lp_wdt_intr_en(&mut self) -> crate::BitWriter<'_, ENABLE_SPEC> {
        <crate::BitWriter<'_, ENABLE_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn apm_intr_en(&mut self) -> crate::BitWriter<'_, ENABLE_SPEC> {
        <crate::BitWriter<'_, ENABLE_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn hp_intr_en(&mut self) -> crate::BitWriter<'_, ENABLE_SPEC> {
        <crate::BitWriter<'_, ENABLE_SPEC>>::new(self, 31)
    }
}
#[doc = "`ENABLE` register"]
pub struct ENABLE_SPEC;
unsafe impl crate::RegisterSpec for ENABLE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xffff_fffc;
}
