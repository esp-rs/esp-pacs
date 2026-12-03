#[doc = "Register `CPU_CORE0_RESET` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CPU_CORE0_RESET` writer"]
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
    #[doc = "Bit 21 - configure the hpcore0 luckup reset enable 0: disable 1:enable"]
    #[inline(always)]
    pub fn hpcore0_lockup_reset_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bits 22:24 - configures the reset length of LP_WDT reset CPU Measurement unit: LP_DYN_FAST_CLK"]
    #[inline(always)]
    pub fn rtc_wdt_cpu_core0_reset_length(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 7) as u8)
    }
    #[doc = "Bit 25 - Configures whether or not LP_WDT can reset CPU 0: LP_WDT could not reset CPU when LP_WDT timeout 1: LP_WDT could reset CPU when LP_WDT timeout"]
    #[inline(always)]
    pub fn rtc_wdt_cpu_core0_reset_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bits 26:30 - configure the time between CPU stall and reset Measurement unit: LP_DYN_FAST_CLK"]
    #[inline(always)]
    pub fn cpu_core0_stall_wait(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 26) & 0x1f) as u8)
    }
    #[doc = "Bit 31 - Configures whether or not CPU entry stall state before LP_WDT and software reset CPU 0: CPU will not entry stall state before LP_WDT and software reset CPU 1: CPU will entry stall state before LP_WDT and software reset CPU"]
    #[inline(always)]
    pub fn cpu_core0_stall_en(&self) -> crate::BitReader {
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
    #[doc = "Bit 21 - configure the hpcore0 luckup reset enable 0: disable 1:enable"]
    #[inline(always)]
    pub fn hpcore0_lockup_reset_en(&mut self) -> crate::BitWriter<'_, CPU_CORE0_RESET_SPEC> {
        <crate::BitWriter<'_, CPU_CORE0_RESET_SPEC>>::new(self, 21)
    }
    #[doc = "Bits 22:24 - configures the reset length of LP_WDT reset CPU Measurement unit: LP_DYN_FAST_CLK"]
    #[inline(always)]
    pub fn rtc_wdt_cpu_core0_reset_length(
        &mut self,
    ) -> crate::FieldWriter<'_, CPU_CORE0_RESET_SPEC, 3> {
        <crate::FieldWriter<'_, CPU_CORE0_RESET_SPEC, 3>>::new(self, 22)
    }
    #[doc = "Bit 25 - Configures whether or not LP_WDT can reset CPU 0: LP_WDT could not reset CPU when LP_WDT timeout 1: LP_WDT could reset CPU when LP_WDT timeout"]
    #[inline(always)]
    pub fn rtc_wdt_cpu_core0_reset_en(&mut self) -> crate::BitWriter<'_, CPU_CORE0_RESET_SPEC> {
        <crate::BitWriter<'_, CPU_CORE0_RESET_SPEC>>::new(self, 25)
    }
    #[doc = "Bits 26:30 - configure the time between CPU stall and reset Measurement unit: LP_DYN_FAST_CLK"]
    #[inline(always)]
    pub fn cpu_core0_stall_wait(&mut self) -> crate::FieldWriter<'_, CPU_CORE0_RESET_SPEC, 5> {
        <crate::FieldWriter<'_, CPU_CORE0_RESET_SPEC, 5>>::new(self, 26)
    }
    #[doc = "Bit 31 - Configures whether or not CPU entry stall state before LP_WDT and software reset CPU 0: CPU will not entry stall state before LP_WDT and software reset CPU 1: CPU will entry stall state before LP_WDT and software reset CPU"]
    #[inline(always)]
    pub fn cpu_core0_stall_en(&mut self) -> crate::BitWriter<'_, CPU_CORE0_RESET_SPEC> {
        <crate::BitWriter<'_, CPU_CORE0_RESET_SPEC>>::new(self, 31)
    }
}
#[doc = "`CPU_CORE0_RESET` register"]
pub struct CPU_CORE0_RESET_SPEC;
unsafe impl crate::RegisterSpec for CPU_CORE0_RESET_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0460_0000;
}
