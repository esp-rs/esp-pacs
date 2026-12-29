#[doc = "Register `CPU_PER_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CPU_PER_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "This field is used to select the PLL clock frequency based on CPU period.\n\nValue on reset: 1"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PLL_FREQ_SEL {
    #[doc = "0: 320 MHz PLL frequency."]
    Pll320m = 0,
    #[doc = "1: 480 MHz PLL frequency."]
    Pll480m = 1,
}
impl From<PLL_FREQ_SEL> for bool {
    #[inline(always)]
    fn from(variant: PLL_FREQ_SEL) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<PLL_FREQ_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> PLL_FREQ_SEL {
        match self.bits {
            false => PLL_FREQ_SEL::Pll320m,
            true => PLL_FREQ_SEL::Pll480m,
        }
    }
    #[doc = "320 MHz PLL frequency."]
    #[inline(always)]
    pub fn is_pll320m(&self) -> bool {
        *self == PLL_FREQ_SEL::Pll320m
    }
    #[doc = "480 MHz PLL frequency."]
    #[inline(always)]
    pub fn is_pll480m(&self) -> bool {
        *self == PLL_FREQ_SEL::Pll480m
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, PLL_FREQ_SEL>
where
    REG: crate::RegisterSpec,
{
    #[doc = "320 MHz PLL frequency."]
    #[inline(always)]
    pub fn pll320m(self) -> &'a mut REG::W {
        self.variant(PLL_FREQ_SEL::Pll320m)
    }
    #[doc = "480 MHz PLL frequency."]
    #[inline(always)]
    pub fn pll480m(self) -> &'a mut REG::W {
        self.variant(PLL_FREQ_SEL::Pll480m)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1 - This field is used to select the clock frequency of CPU or CPU period."]
    #[inline(always)]
    pub fn cpuperiod_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - This field is used to select the PLL clock frequency based on CPU period."]
    #[inline(always)]
    pub fn pll_freq_sel(&self) -> crate::BitReader<PLL_FREQ_SEL> {
        <crate::BitReader<PLL_FREQ_SEL>>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Set this bit to force on CPU wait mode. In this mode, the clock gate of CPU is turned off until any interrupts happen. This mode could also be force on via WAITI instruction."]
    #[inline(always)]
    pub fn cpu_wait_mode_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:7 - Sets the number of delay cycles to enter CPU wait mode after a WAITI instruction."]
    #[inline(always)]
    pub fn cpu_waiti_delay_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - This field is used to select the clock frequency of CPU or CPU period."]
    #[inline(always)]
    pub fn cpuperiod_sel(&mut self) -> crate::FieldWriter<'_, CPU_PER_CONF_SPEC, 2> {
        <crate::FieldWriter<'_, CPU_PER_CONF_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bit 2 - This field is used to select the PLL clock frequency based on CPU period."]
    #[inline(always)]
    pub fn pll_freq_sel(&mut self) -> crate::BitWriter<'_, CPU_PER_CONF_SPEC, PLL_FREQ_SEL> {
        <crate::BitWriter<'_, CPU_PER_CONF_SPEC, PLL_FREQ_SEL>>::new(self, 2)
    }
    #[doc = "Bit 3 - Set this bit to force on CPU wait mode. In this mode, the clock gate of CPU is turned off until any interrupts happen. This mode could also be force on via WAITI instruction."]
    #[inline(always)]
    pub fn cpu_wait_mode_force_on(&mut self) -> crate::BitWriter<'_, CPU_PER_CONF_SPEC> {
        <crate::BitWriter<'_, CPU_PER_CONF_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 4:7 - Sets the number of delay cycles to enter CPU wait mode after a WAITI instruction."]
    #[inline(always)]
    pub fn cpu_waiti_delay_num(&mut self) -> crate::FieldWriter<'_, CPU_PER_CONF_SPEC, 4> {
        <crate::FieldWriter<'_, CPU_PER_CONF_SPEC, 4>>::new(self, 4)
    }
}
#[doc = "`CPU_PER_CONF` register"]
pub struct CPU_PER_CONF_SPEC;
unsafe impl crate::RegisterSpec for CPU_PER_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0c;
}
