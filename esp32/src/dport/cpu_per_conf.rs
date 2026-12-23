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
#[doc = "\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CPUPERIOD_SEL {
    #[doc = "0: 80 MHz with PLL (PLL/4), or APLL/4."]
    Mhz80  = 0,
    #[doc = "1: 160 MHz with PLL (PLL/2), or APLL/2."]
    Mhz160 = 1,
    #[doc = "2: 240 MHz with 480 MHz PLL (PLL/2)."]
    Mhz240 = 2,
}
impl From<CPUPERIOD_SEL> for u8 {
    #[inline(always)]
    fn from(variant: CPUPERIOD_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for CPUPERIOD_SEL {
    type Ux = u8;
}
impl crate::IsEnum for CPUPERIOD_SEL {}
impl crate::FieldReader<CPUPERIOD_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<CPUPERIOD_SEL> {
        match self.bits {
            0 => Some(CPUPERIOD_SEL::Mhz80),
            1 => Some(CPUPERIOD_SEL::Mhz160),
            2 => Some(CPUPERIOD_SEL::Mhz240),
            _ => None,
        }
    }
    #[doc = "80 MHz with PLL (PLL/4), or APLL/4."]
    #[inline(always)]
    pub fn is_mhz80(&self) -> bool {
        *self == CPUPERIOD_SEL::Mhz80
    }
    #[doc = "160 MHz with PLL (PLL/2), or APLL/2."]
    #[inline(always)]
    pub fn is_mhz160(&self) -> bool {
        *self == CPUPERIOD_SEL::Mhz160
    }
    #[doc = "240 MHz with 480 MHz PLL (PLL/2)."]
    #[inline(always)]
    pub fn is_mhz240(&self) -> bool {
        *self == CPUPERIOD_SEL::Mhz240
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, CPUPERIOD_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "80 MHz with PLL (PLL/4), or APLL/4."]
    #[inline(always)]
    pub fn mhz80(self) -> &'a mut REG::W {
        self.variant(CPUPERIOD_SEL::Mhz80)
    }
    #[doc = "160 MHz with PLL (PLL/2), or APLL/2."]
    #[inline(always)]
    pub fn mhz160(self) -> &'a mut REG::W {
        self.variant(CPUPERIOD_SEL::Mhz160)
    }
    #[doc = "240 MHz with 480 MHz PLL (PLL/2)."]
    #[inline(always)]
    pub fn mhz240(self) -> &'a mut REG::W {
        self.variant(CPUPERIOD_SEL::Mhz240)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn cpuperiod_sel(&self) -> crate::FieldReader<CPUPERIOD_SEL> {
        <crate::FieldReader<CPUPERIOD_SEL>>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn lowspeed_clk_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn fast_clk_rtc_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn cpuperiod_sel(&mut self) -> crate::FieldWriter<'_, CPU_PER_CONF_SPEC, 2, CPUPERIOD_SEL> {
        <crate::FieldWriter<'_, CPU_PER_CONF_SPEC, 2, CPUPERIOD_SEL>>::new(self, 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn lowspeed_clk_sel(&mut self) -> crate::BitWriter<'_, CPU_PER_CONF_SPEC> {
        <crate::BitWriter<'_, CPU_PER_CONF_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn fast_clk_rtc_sel(&mut self) -> crate::BitWriter<'_, CPU_PER_CONF_SPEC> {
        <crate::BitWriter<'_, CPU_PER_CONF_SPEC>>::new(self, 3)
    }
}
#[doc = "`CPU_PER_CONF` register"]
pub struct CPU_PER_CONF_SPEC;
unsafe impl crate::RegisterSpec for CPU_PER_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
