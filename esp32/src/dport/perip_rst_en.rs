#[doc = "Register `PERIP_RST_EN` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PERIP_RST_EN` writer"]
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
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn timers_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn spi01_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn uart_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn wdg_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn i2s0_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn uart1_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn spi2_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn i2c_ext0_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn uhci0_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn rmt_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn pcnt_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn ledc_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn uhci1_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn timergroup_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn efuse_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn timergroup1_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn spi3_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn pwm0_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn i2c_ext1_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn twai_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn pwm1_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn i2s1_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn spi_dma_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn uart2_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn uart_mem_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn pwm2_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn pwm3_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn timers_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn spi01_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn uart_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn wdg_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn i2s0_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn uart1_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn spi2_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn i2c_ext0_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn uhci0_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn rmt_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn pcnt_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn ledc_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn uhci1_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn timergroup_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn efuse_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn timergroup1_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn spi3_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn pwm0_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn i2c_ext1_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn twai_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn pwm1_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn i2s1_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn spi_dma_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn uart2_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn uart_mem_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn pwm2_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn pwm3_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN_SPEC>>::new(self, 26)
    }
}
#[doc = "`PERIP_RST_EN` register"]
pub struct PERIP_RST_EN_SPEC;
unsafe impl crate::RegisterSpec for PERIP_RST_EN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
