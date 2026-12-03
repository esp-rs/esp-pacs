#[doc = "Register `CH_POWER_UP_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CH_POWER_UP_CONF` writer"]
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
    #[doc = "Bit 0 - Configures whether or not to power up ch0.\\\\0: power down\\\\1: power up"]
    #[inline(always)]
    pub fn ch0_power_up(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configures whether or not to power up ch1.\\\\0: power down\\\\1: power up"]
    #[inline(always)]
    pub fn ch1_power_up(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Configures whether or not to power up ch2.\\\\0: power down\\\\1: power up"]
    #[inline(always)]
    pub fn ch2_power_up(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Configures whether or not to power up ch3.\\\\0: power down\\\\1: power up"]
    #[inline(always)]
    pub fn ch3_power_up(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Configures whether or not to power up ch4.\\\\0: power down\\\\1: power up"]
    #[inline(always)]
    pub fn ch4_power_up(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Configures whether or not to power up ch5.\\\\0: power down\\\\1: power up"]
    #[inline(always)]
    pub fn ch5_power_up(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Configures whether or not to power up ch6.\\\\0: power down\\\\1: power up"]
    #[inline(always)]
    pub fn ch6_power_up(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Configures whether or not to power up ch7.\\\\0: power down\\\\1: power up"]
    #[inline(always)]
    pub fn ch7_power_up(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Configures whether or not to open ch0 clock gate.\\\\0: Open the clock gate only when ch0 is power up\\\\1: Force open the clock gate for ch0"]
    #[inline(always)]
    pub fn ch0_clk_gate_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Configures whether or not to open ch1 clock gate.\\\\0: Open the clock gate only when ch1 is power up\\\\1: Force open the clock gate for ch1"]
    #[inline(always)]
    pub fn ch1_clk_gate_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Configures whether or not to open ch2 clock gate.\\\\0: Open the clock gate only when ch2 is power up\\\\1: Force open the clock gate for ch2"]
    #[inline(always)]
    pub fn ch2_clk_gate_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Configures whether or not to open ch3 clock gate.\\\\0: Open the clock gate only when ch3 is power up\\\\1: Force open the clock gate for ch3"]
    #[inline(always)]
    pub fn ch3_clk_gate_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Configures whether or not to open ch4 clock gate.\\\\0: Open the clock gate only when ch4 is power up\\\\1: Force open the clock gate for ch4"]
    #[inline(always)]
    pub fn ch4_clk_gate_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Configures whether or not to open ch5 clock gate.\\\\0: Open the clock gate only when ch5 is power up\\\\1: Force open the clock gate for ch5"]
    #[inline(always)]
    pub fn ch5_clk_gate_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Configures whether or not to open ch6 clock gate.\\\\0: Open the clock gate only when ch6 is power up\\\\1: Force open the clock gate for ch6"]
    #[inline(always)]
    pub fn ch6_clk_gate_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Configures whether or not to open ch7 clock gate.\\\\0: Open the clock gate only when ch7 is power up\\\\1: Force open the clock gate for ch7"]
    #[inline(always)]
    pub fn ch7_clk_gate_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether or not to power up ch0.\\\\0: power down\\\\1: power up"]
    #[inline(always)]
    pub fn ch0_power_up(&mut self) -> crate::BitWriter<'_, CH_POWER_UP_CONF_SPEC> {
        <crate::BitWriter<'_, CH_POWER_UP_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures whether or not to power up ch1.\\\\0: power down\\\\1: power up"]
    #[inline(always)]
    pub fn ch1_power_up(&mut self) -> crate::BitWriter<'_, CH_POWER_UP_CONF_SPEC> {
        <crate::BitWriter<'_, CH_POWER_UP_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures whether or not to power up ch2.\\\\0: power down\\\\1: power up"]
    #[inline(always)]
    pub fn ch2_power_up(&mut self) -> crate::BitWriter<'_, CH_POWER_UP_CONF_SPEC> {
        <crate::BitWriter<'_, CH_POWER_UP_CONF_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configures whether or not to power up ch3.\\\\0: power down\\\\1: power up"]
    #[inline(always)]
    pub fn ch3_power_up(&mut self) -> crate::BitWriter<'_, CH_POWER_UP_CONF_SPEC> {
        <crate::BitWriter<'_, CH_POWER_UP_CONF_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Configures whether or not to power up ch4.\\\\0: power down\\\\1: power up"]
    #[inline(always)]
    pub fn ch4_power_up(&mut self) -> crate::BitWriter<'_, CH_POWER_UP_CONF_SPEC> {
        <crate::BitWriter<'_, CH_POWER_UP_CONF_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Configures whether or not to power up ch5.\\\\0: power down\\\\1: power up"]
    #[inline(always)]
    pub fn ch5_power_up(&mut self) -> crate::BitWriter<'_, CH_POWER_UP_CONF_SPEC> {
        <crate::BitWriter<'_, CH_POWER_UP_CONF_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Configures whether or not to power up ch6.\\\\0: power down\\\\1: power up"]
    #[inline(always)]
    pub fn ch6_power_up(&mut self) -> crate::BitWriter<'_, CH_POWER_UP_CONF_SPEC> {
        <crate::BitWriter<'_, CH_POWER_UP_CONF_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Configures whether or not to power up ch7.\\\\0: power down\\\\1: power up"]
    #[inline(always)]
    pub fn ch7_power_up(&mut self) -> crate::BitWriter<'_, CH_POWER_UP_CONF_SPEC> {
        <crate::BitWriter<'_, CH_POWER_UP_CONF_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Configures whether or not to open ch0 clock gate.\\\\0: Open the clock gate only when ch0 is power up\\\\1: Force open the clock gate for ch0"]
    #[inline(always)]
    pub fn ch0_clk_gate_force_on(&mut self) -> crate::BitWriter<'_, CH_POWER_UP_CONF_SPEC> {
        <crate::BitWriter<'_, CH_POWER_UP_CONF_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Configures whether or not to open ch1 clock gate.\\\\0: Open the clock gate only when ch1 is power up\\\\1: Force open the clock gate for ch1"]
    #[inline(always)]
    pub fn ch1_clk_gate_force_on(&mut self) -> crate::BitWriter<'_, CH_POWER_UP_CONF_SPEC> {
        <crate::BitWriter<'_, CH_POWER_UP_CONF_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Configures whether or not to open ch2 clock gate.\\\\0: Open the clock gate only when ch2 is power up\\\\1: Force open the clock gate for ch2"]
    #[inline(always)]
    pub fn ch2_clk_gate_force_on(&mut self) -> crate::BitWriter<'_, CH_POWER_UP_CONF_SPEC> {
        <crate::BitWriter<'_, CH_POWER_UP_CONF_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Configures whether or not to open ch3 clock gate.\\\\0: Open the clock gate only when ch3 is power up\\\\1: Force open the clock gate for ch3"]
    #[inline(always)]
    pub fn ch3_clk_gate_force_on(&mut self) -> crate::BitWriter<'_, CH_POWER_UP_CONF_SPEC> {
        <crate::BitWriter<'_, CH_POWER_UP_CONF_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Configures whether or not to open ch4 clock gate.\\\\0: Open the clock gate only when ch4 is power up\\\\1: Force open the clock gate for ch4"]
    #[inline(always)]
    pub fn ch4_clk_gate_force_on(&mut self) -> crate::BitWriter<'_, CH_POWER_UP_CONF_SPEC> {
        <crate::BitWriter<'_, CH_POWER_UP_CONF_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Configures whether or not to open ch5 clock gate.\\\\0: Open the clock gate only when ch5 is power up\\\\1: Force open the clock gate for ch5"]
    #[inline(always)]
    pub fn ch5_clk_gate_force_on(&mut self) -> crate::BitWriter<'_, CH_POWER_UP_CONF_SPEC> {
        <crate::BitWriter<'_, CH_POWER_UP_CONF_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Configures whether or not to open ch6 clock gate.\\\\0: Open the clock gate only when ch6 is power up\\\\1: Force open the clock gate for ch6"]
    #[inline(always)]
    pub fn ch6_clk_gate_force_on(&mut self) -> crate::BitWriter<'_, CH_POWER_UP_CONF_SPEC> {
        <crate::BitWriter<'_, CH_POWER_UP_CONF_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Configures whether or not to open ch7 clock gate.\\\\0: Open the clock gate only when ch7 is power up\\\\1: Force open the clock gate for ch7"]
    #[inline(always)]
    pub fn ch7_clk_gate_force_on(&mut self) -> crate::BitWriter<'_, CH_POWER_UP_CONF_SPEC> {
        <crate::BitWriter<'_, CH_POWER_UP_CONF_SPEC>>::new(self, 15)
    }
}
#[doc = "`CH_POWER_UP_CONF` register"]
pub struct CH_POWER_UP_CONF_SPEC;
unsafe impl crate::RegisterSpec for CH_POWER_UP_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x01;
}
