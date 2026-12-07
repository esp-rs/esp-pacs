#[doc = "Register `CPU_WAITI_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CPU_WAITI_CONF` writer"]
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
    #[doc = "Bits 0:1 - Reserved. This filed has been replaced by PCR_CPU_DIV_NUM"]
    #[inline(always)]
    pub fn cpuperiod_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - Reserved. This filed has been replaced by PCR_CPU_DIV_NUM"]
    #[inline(always)]
    pub fn pll_freq_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Set 1 to force cpu1_waiti_clk enable."]
    #[inline(always)]
    pub fn cpu1_wait_mode_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Set 1 to force cpu0_waiti_clk enable."]
    #[inline(always)]
    pub fn cpu0_wait_mode_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 5:8 - This field used to set delay cycle when cpu enter waiti mode, after delay waiti_clk will close"]
    #[inline(always)]
    pub fn cpu_waiti_delay_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 0x0f) as u8)
    }
    #[doc = "Bit 9 - Set 1 to enable cpu freq decrease to ahb freq when cpu enter waiti mode"]
    #[inline(always)]
    pub fn cpu_wfi_decrease_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 3 - Set 1 to force cpu1_waiti_clk enable."]
    #[inline(always)]
    pub fn cpu1_wait_mode_force_on(&mut self) -> crate::BitWriter<'_, CPU_WAITI_CONF_SPEC> {
        <crate::BitWriter<'_, CPU_WAITI_CONF_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Set 1 to force cpu0_waiti_clk enable."]
    #[inline(always)]
    pub fn cpu0_wait_mode_force_on(&mut self) -> crate::BitWriter<'_, CPU_WAITI_CONF_SPEC> {
        <crate::BitWriter<'_, CPU_WAITI_CONF_SPEC>>::new(self, 4)
    }
    #[doc = "Bits 5:8 - This field used to set delay cycle when cpu enter waiti mode, after delay waiti_clk will close"]
    #[inline(always)]
    pub fn cpu_waiti_delay_num(&mut self) -> crate::FieldWriter<'_, CPU_WAITI_CONF_SPEC, 4> {
        <crate::FieldWriter<'_, CPU_WAITI_CONF_SPEC, 4>>::new(self, 5)
    }
    #[doc = "Bit 9 - Set 1 to enable cpu freq decrease to ahb freq when cpu enter waiti mode"]
    #[inline(always)]
    pub fn cpu_wfi_decrease_en(&mut self) -> crate::BitWriter<'_, CPU_WAITI_CONF_SPEC> {
        <crate::BitWriter<'_, CPU_WAITI_CONF_SPEC>>::new(self, 9)
    }
}
#[doc = "`CPU_WAITI_CONF` register"]
pub struct CPU_WAITI_CONF_SPEC;
unsafe impl crate::RegisterSpec for CPU_WAITI_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1d;
}
