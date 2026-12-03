#[doc = "Register `CPUCORE_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CPUCORE_CFG` writer"]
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
    #[doc = "Bits 0:7 - enable cpu 0 entry stall status 0x86: entry stall status Others : no operation"]
    #[inline(always)]
    pub fn cpu_core0_sw_stall(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 9 - reserved"]
    #[inline(always)]
    pub fn cpu_core0_ocd_halt_on_reset(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - configure core 0 boot address 1: ROM 0: lp memory"]
    #[inline(always)]
    pub fn cpu_core0_stat_vector_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bits 16:23 - enable core 1 entry stall status 0x86: entry stall status Others : no operation"]
    #[inline(always)]
    pub fn cpu_core1_sw_stall(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bit 25 - reserved"]
    #[inline(always)]
    pub fn cpu_core1_ocd_halt_on_reset(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - configure core1 boot address 1: ROM 0: lp memory"]
    #[inline(always)]
    pub fn cpu_core1_stat_vector_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 31 - selete which core run_stall to lp_timer 1: core1 0: core0"]
    #[inline(always)]
    pub fn systimer_stall_sel(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:7 - enable cpu 0 entry stall status 0x86: entry stall status Others : no operation"]
    #[inline(always)]
    pub fn cpu_core0_sw_stall(&mut self) -> crate::FieldWriter<'_, CPUCORE_CFG_SPEC, 8> {
        <crate::FieldWriter<'_, CPUCORE_CFG_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bit 8 - enable core 0 reset by software 1: reset 0: no operation"]
    #[inline(always)]
    pub fn cpu_core0_sw_reset(&mut self) -> crate::BitWriter<'_, CPUCORE_CFG_SPEC> {
        <crate::BitWriter<'_, CPUCORE_CFG_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - reserved"]
    #[inline(always)]
    pub fn cpu_core0_ocd_halt_on_reset(&mut self) -> crate::BitWriter<'_, CPUCORE_CFG_SPEC> {
        <crate::BitWriter<'_, CPUCORE_CFG_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - configure core 0 boot address 1: ROM 0: lp memory"]
    #[inline(always)]
    pub fn cpu_core0_stat_vector_sel(&mut self) -> crate::BitWriter<'_, CPUCORE_CFG_SPEC> {
        <crate::BitWriter<'_, CPUCORE_CFG_SPEC>>::new(self, 10)
    }
    #[doc = "Bits 16:23 - enable core 1 entry stall status 0x86: entry stall status Others : no operation"]
    #[inline(always)]
    pub fn cpu_core1_sw_stall(&mut self) -> crate::FieldWriter<'_, CPUCORE_CFG_SPEC, 8> {
        <crate::FieldWriter<'_, CPUCORE_CFG_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bit 24 - enable core1 reset by software 1: reset 0: no operation"]
    #[inline(always)]
    pub fn cpu_core1_sw_reset(&mut self) -> crate::BitWriter<'_, CPUCORE_CFG_SPEC> {
        <crate::BitWriter<'_, CPUCORE_CFG_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - reserved"]
    #[inline(always)]
    pub fn cpu_core1_ocd_halt_on_reset(&mut self) -> crate::BitWriter<'_, CPUCORE_CFG_SPEC> {
        <crate::BitWriter<'_, CPUCORE_CFG_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - configure core1 boot address 1: ROM 0: lp memory"]
    #[inline(always)]
    pub fn cpu_core1_stat_vector_sel(&mut self) -> crate::BitWriter<'_, CPUCORE_CFG_SPEC> {
        <crate::BitWriter<'_, CPUCORE_CFG_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 31 - selete which core run_stall to lp_timer 1: core1 0: core0"]
    #[inline(always)]
    pub fn systimer_stall_sel(&mut self) -> crate::BitWriter<'_, CPUCORE_CFG_SPEC> {
        <crate::BitWriter<'_, CPUCORE_CFG_SPEC>>::new(self, 31)
    }
}
#[doc = "`CPUCORE_CFG` register"]
pub struct CPUCORE_CFG_SPEC;
unsafe impl crate::RegisterSpec for CPUCORE_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0400_0400;
}
