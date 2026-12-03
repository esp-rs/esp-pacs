#[doc = "Register `TIMER_POWER_UP_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TIMER_POWER_UP_CONF` writer"]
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
    #[doc = "Bit 0 - Configures whether or not to power up timer0.\\\\0: power down\\\\1: power up"]
    #[inline(always)]
    pub fn timer0_power_up(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configures whether or not to power up timer1.\\\\0: power down\\\\1: power up"]
    #[inline(always)]
    pub fn timer1_power_up(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Configures whether or not to power up timer2.\\\\0: power down\\\\1: power up"]
    #[inline(always)]
    pub fn timer2_power_up(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Configures whether or not to power up timer3.\\\\0: power down\\\\1: power up"]
    #[inline(always)]
    pub fn timer3_power_up(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Configures whether or not to open timer0 clock gate.\\\\0: Open the clock gate only when timer0 is power up\\\\1: Force open the clock gate for timer0"]
    #[inline(always)]
    pub fn timer0_clk_gate_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Configures whether or not to open timer1 clock gate.\\\\0: Open the clock gate only when timer1 is power up\\\\1: Force open the clock gate for timer1"]
    #[inline(always)]
    pub fn timer1_clk_gate_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Configures whether or not to open timer2 clock gate.\\\\0: Open the clock gate only when timer2 is power up\\\\1: Force open the clock gate for timer2"]
    #[inline(always)]
    pub fn timer2_clk_gate_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Configures whether or not to open timer3 clock gate.\\\\0: Open the clock gate only when timer3 is power up\\\\1: Force open the clock gate for timer3"]
    #[inline(always)]
    pub fn timer3_clk_gate_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether or not to power up timer0.\\\\0: power down\\\\1: power up"]
    #[inline(always)]
    pub fn timer0_power_up(&mut self) -> crate::BitWriter<'_, TIMER_POWER_UP_CONF_SPEC> {
        <crate::BitWriter<'_, TIMER_POWER_UP_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures whether or not to power up timer1.\\\\0: power down\\\\1: power up"]
    #[inline(always)]
    pub fn timer1_power_up(&mut self) -> crate::BitWriter<'_, TIMER_POWER_UP_CONF_SPEC> {
        <crate::BitWriter<'_, TIMER_POWER_UP_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures whether or not to power up timer2.\\\\0: power down\\\\1: power up"]
    #[inline(always)]
    pub fn timer2_power_up(&mut self) -> crate::BitWriter<'_, TIMER_POWER_UP_CONF_SPEC> {
        <crate::BitWriter<'_, TIMER_POWER_UP_CONF_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configures whether or not to power up timer3.\\\\0: power down\\\\1: power up"]
    #[inline(always)]
    pub fn timer3_power_up(&mut self) -> crate::BitWriter<'_, TIMER_POWER_UP_CONF_SPEC> {
        <crate::BitWriter<'_, TIMER_POWER_UP_CONF_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Configures whether or not to open timer0 clock gate.\\\\0: Open the clock gate only when timer0 is power up\\\\1: Force open the clock gate for timer0"]
    #[inline(always)]
    pub fn timer0_clk_gate_force_on(&mut self) -> crate::BitWriter<'_, TIMER_POWER_UP_CONF_SPEC> {
        <crate::BitWriter<'_, TIMER_POWER_UP_CONF_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Configures whether or not to open timer1 clock gate.\\\\0: Open the clock gate only when timer1 is power up\\\\1: Force open the clock gate for timer1"]
    #[inline(always)]
    pub fn timer1_clk_gate_force_on(&mut self) -> crate::BitWriter<'_, TIMER_POWER_UP_CONF_SPEC> {
        <crate::BitWriter<'_, TIMER_POWER_UP_CONF_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Configures whether or not to open timer2 clock gate.\\\\0: Open the clock gate only when timer2 is power up\\\\1: Force open the clock gate for timer2"]
    #[inline(always)]
    pub fn timer2_clk_gate_force_on(&mut self) -> crate::BitWriter<'_, TIMER_POWER_UP_CONF_SPEC> {
        <crate::BitWriter<'_, TIMER_POWER_UP_CONF_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Configures whether or not to open timer3 clock gate.\\\\0: Open the clock gate only when timer3 is power up\\\\1: Force open the clock gate for timer3"]
    #[inline(always)]
    pub fn timer3_clk_gate_force_on(&mut self) -> crate::BitWriter<'_, TIMER_POWER_UP_CONF_SPEC> {
        <crate::BitWriter<'_, TIMER_POWER_UP_CONF_SPEC>>::new(self, 7)
    }
}
#[doc = "`TIMER_POWER_UP_CONF` register"]
pub struct TIMER_POWER_UP_CONF_SPEC;
unsafe impl crate::RegisterSpec for TIMER_POWER_UP_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x01;
}
