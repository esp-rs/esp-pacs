#[doc = "Register `PERIP_CLK_EN0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PERIP_CLK_EN0` writer"]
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
    #[doc = "Bit 0 - Set this bit to enable clock of timers."]
    #[inline(always)]
    pub fn timers_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set this bit to enable clock of SPI0 and SPI1."]
    #[inline(always)]
    pub fn spi01_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Set this bit to enable clock of UART0."]
    #[inline(always)]
    pub fn uart_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Set this bit to enable clock of WDG."]
    #[inline(always)]
    pub fn wdg_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Set this bit to enable clock of I2S0."]
    #[inline(always)]
    pub fn i2s0_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Set this bit to enable clock of UART1."]
    #[inline(always)]
    pub fn uart1_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Set this bit to enable clock of SPI2."]
    #[inline(always)]
    pub fn spi2_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Set this bit to enable clock of I2C EXT0."]
    #[inline(always)]
    pub fn i2c_ext0_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Set this bit to enable clock of UHCI0."]
    #[inline(always)]
    pub fn uhci0_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Set this bit to enable clock of remote controller."]
    #[inline(always)]
    pub fn rmt_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Set this bit to enable clock of pulse count."]
    #[inline(always)]
    pub fn pcnt_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Set this bit to enable clock of LED PWM."]
    #[inline(always)]
    pub fn ledc_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Set this bit to enable clock of UHCI1."]
    #[inline(always)]
    pub fn uhci1_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Set this bit to enable clock of timer group0."]
    #[inline(always)]
    pub fn timergroup_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Set this bit to enable clock of eFuse."]
    #[inline(always)]
    pub fn efuse_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Set this bit to enable clock of timer group1."]
    #[inline(always)]
    pub fn timergroup1_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Set this bit to enable clock of SPI3."]
    #[inline(always)]
    pub fn spi3_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Set this bit to enable clock of PWM0."]
    #[inline(always)]
    pub fn pwm0_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Set this bit to enable clock of I2C EXT1."]
    #[inline(always)]
    pub fn i2c_ext1_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Set this bit to enable clock of CAN."]
    #[inline(always)]
    pub fn twai_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Set this bit to enable clock of PWM1."]
    #[inline(always)]
    pub fn pwm1_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Set this bit to enable clock of I2S1."]
    #[inline(always)]
    pub fn i2s1_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Set this bit to enable clock of SPI2 DMA."]
    #[inline(always)]
    pub fn spi2_dma_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Set this bit to enable clock of USB."]
    #[inline(always)]
    pub fn usb_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - Set this bit to enable clock of UART memory."]
    #[inline(always)]
    pub fn uart_mem_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Set this bit to enable clock of PWM2."]
    #[inline(always)]
    pub fn pwm2_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Set this bit to enable clock of PWM3."]
    #[inline(always)]
    pub fn pwm3_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Set this bit to enable clock of SPI3 DMA."]
    #[inline(always)]
    pub fn spi3_dma_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Set this bit to enable clock of SAR ADC."]
    #[inline(always)]
    pub fn apb_saradc_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Set this bit to enable clock of system timer."]
    #[inline(always)]
    pub fn systimer_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Set this bit to enable clock of aribiter of ADC2."]
    #[inline(always)]
    pub fn adc2_arb_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Set this bit to enable clock of SPI4."]
    #[inline(always)]
    pub fn spi4_clk_en(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - Set this bit to enable clock of timers."]
    #[inline(always)]
    pub fn timers_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set this bit to enable clock of SPI0 and SPI1."]
    #[inline(always)]
    pub fn spi01_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set this bit to enable clock of UART0."]
    #[inline(always)]
    pub fn uart_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Set this bit to enable clock of WDG."]
    #[inline(always)]
    pub fn wdg_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Set this bit to enable clock of I2S0."]
    #[inline(always)]
    pub fn i2s0_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Set this bit to enable clock of UART1."]
    #[inline(always)]
    pub fn uart1_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Set this bit to enable clock of SPI2."]
    #[inline(always)]
    pub fn spi2_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Set this bit to enable clock of I2C EXT0."]
    #[inline(always)]
    pub fn i2c_ext0_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Set this bit to enable clock of UHCI0."]
    #[inline(always)]
    pub fn uhci0_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Set this bit to enable clock of remote controller."]
    #[inline(always)]
    pub fn rmt_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Set this bit to enable clock of pulse count."]
    #[inline(always)]
    pub fn pcnt_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Set this bit to enable clock of LED PWM."]
    #[inline(always)]
    pub fn ledc_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Set this bit to enable clock of UHCI1."]
    #[inline(always)]
    pub fn uhci1_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Set this bit to enable clock of timer group0."]
    #[inline(always)]
    pub fn timergroup_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Set this bit to enable clock of eFuse."]
    #[inline(always)]
    pub fn efuse_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Set this bit to enable clock of timer group1."]
    #[inline(always)]
    pub fn timergroup1_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - Set this bit to enable clock of SPI3."]
    #[inline(always)]
    pub fn spi3_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Set this bit to enable clock of PWM0."]
    #[inline(always)]
    pub fn pwm0_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - Set this bit to enable clock of I2C EXT1."]
    #[inline(always)]
    pub fn i2c_ext1_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Set this bit to enable clock of CAN."]
    #[inline(always)]
    pub fn twai_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Set this bit to enable clock of PWM1."]
    #[inline(always)]
    pub fn pwm1_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Set this bit to enable clock of I2S1."]
    #[inline(always)]
    pub fn i2s1_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - Set this bit to enable clock of SPI2 DMA."]
    #[inline(always)]
    pub fn spi2_dma_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - Set this bit to enable clock of USB."]
    #[inline(always)]
    pub fn usb_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - Set this bit to enable clock of UART memory."]
    #[inline(always)]
    pub fn uart_mem_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - Set this bit to enable clock of PWM2."]
    #[inline(always)]
    pub fn pwm2_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - Set this bit to enable clock of PWM3."]
    #[inline(always)]
    pub fn pwm3_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - Set this bit to enable clock of SPI3 DMA."]
    #[inline(always)]
    pub fn spi3_dma_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Set this bit to enable clock of SAR ADC."]
    #[inline(always)]
    pub fn apb_saradc_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Set this bit to enable clock of system timer."]
    #[inline(always)]
    pub fn systimer_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Set this bit to enable clock of aribiter of ADC2."]
    #[inline(always)]
    pub fn adc2_arb_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Set this bit to enable clock of SPI4."]
    #[inline(always)]
    pub fn spi4_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 31)
    }
}
#[doc = "`PERIP_CLK_EN0` register"]
pub struct PERIP_CLK_EN0_SPEC;
unsafe impl crate::RegisterSpec for PERIP_CLK_EN0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xf9c1_e06f;
}
