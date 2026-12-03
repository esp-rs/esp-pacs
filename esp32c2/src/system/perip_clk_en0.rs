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
    #[doc = "Bit 1 - Set 1 to enable SPI01 clock"]
    #[inline(always)]
    pub fn spi01_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Set 1 to enable UART clock"]
    #[inline(always)]
    pub fn uart_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 5 - Set 1 to enable UART1 clock"]
    #[inline(always)]
    pub fn uart1_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Set 1 to enable SPI2 clock"]
    #[inline(always)]
    pub fn spi2_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Set 1 to enable I2C_EXT0 clock"]
    #[inline(always)]
    pub fn i2c_ext0_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 11 - Set 1 to enable LEDC clock"]
    #[inline(always)]
    pub fn ledc_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 13 - Set 1 to enable TIMERGROUP clock"]
    #[inline(always)]
    pub fn timergroup_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 24 - Set 1 to enable UART_MEM clock"]
    #[inline(always)]
    pub fn uart_mem_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 28 - Set 1 to enable APB_SARADC clock"]
    #[inline(always)]
    pub fn apb_saradc_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Set 1 to enable SYSTEMTIMER clock"]
    #[inline(always)]
    pub fn systimer_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Set 1 to enable ADC2_ARB clock"]
    #[inline(always)]
    pub fn adc2_arb_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 1 - Set 1 to enable SPI01 clock"]
    #[inline(always)]
    pub fn spi01_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set 1 to enable UART clock"]
    #[inline(always)]
    pub fn uart_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 5 - Set 1 to enable UART1 clock"]
    #[inline(always)]
    pub fn uart1_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Set 1 to enable SPI2 clock"]
    #[inline(always)]
    pub fn spi2_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Set 1 to enable I2C_EXT0 clock"]
    #[inline(always)]
    pub fn i2c_ext0_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 11 - Set 1 to enable LEDC clock"]
    #[inline(always)]
    pub fn ledc_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 13 - Set 1 to enable TIMERGROUP clock"]
    #[inline(always)]
    pub fn timergroup_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 24 - Set 1 to enable UART_MEM clock"]
    #[inline(always)]
    pub fn uart_mem_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 28 - Set 1 to enable APB_SARADC clock"]
    #[inline(always)]
    pub fn apb_saradc_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Set 1 to enable SYSTEMTIMER clock"]
    #[inline(always)]
    pub fn systimer_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Set 1 to enable ADC2_ARB clock"]
    #[inline(always)]
    pub fn adc2_arb_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN0_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN0_SPEC>>::new(self, 30)
    }
}
#[doc = "`PERIP_CLK_EN0` register"]
pub struct PERIP_CLK_EN0_SPEC;
unsafe impl crate::RegisterSpec for PERIP_CLK_EN0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x7100_2066;
}
