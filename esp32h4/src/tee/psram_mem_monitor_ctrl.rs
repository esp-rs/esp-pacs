#[doc = "Register `PSRAM_MEM_MONITOR_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PSRAM_MEM_MONITOR_CTRL` writer"]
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
    #[doc = "Bit 0 - Configures psram_mem_monitor registers read permission in tee mode.\\\\ 0: can not be read \\\\ 1: can be read \\\\"]
    #[inline(always)]
    pub fn read_tee_psram_mem_monitor(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configures psram_mem_monitor registers read permission in ree0 mode.\\\\ 0: can not be read \\\\ 1: can be read \\\\"]
    #[inline(always)]
    pub fn read_ree0_psram_mem_monitor(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Configures psram_mem_monitor registers read permission in ree1 mode.\\\\ 0: can not be read \\\\ 1: can be read \\\\"]
    #[inline(always)]
    pub fn read_ree1_psram_mem_monitor(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Configures psram_mem_monitor registers read permission in ree2 mode.\\\\ 0: can not be read \\\\ 1: can be read \\\\"]
    #[inline(always)]
    pub fn read_ree2_psram_mem_monitor(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Configures psram_mem_monitor registers write permission in tee mode.\\\\ 0: can not be write \\\\ 1: can be write \\\\"]
    #[inline(always)]
    pub fn write_tee_psram_mem_monitor(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Configures psram_mem_monitor registers write permission in ree0 mode.\\\\ 0: can not be write \\\\ 1: can be write \\\\"]
    #[inline(always)]
    pub fn write_ree0_psram_mem_monitor(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Configures psram_mem_monitor registers write permission in ree1 mode.\\\\ 0: can not be write \\\\ 1: can be write \\\\"]
    #[inline(always)]
    pub fn write_ree1_psram_mem_monitor(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Configures psram_mem_monitor registers write permission in ree2 mode.\\\\ 0: can not be write \\\\ 1: can be write \\\\"]
    #[inline(always)]
    pub fn write_ree2_psram_mem_monitor(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - Configures psram_mem_monitor registers read permission in tee mode.\\\\ 0: can not be read \\\\ 1: can be read \\\\"]
    #[inline(always)]
    pub fn read_tee_psram_mem_monitor(
        &mut self,
    ) -> crate::BitWriter<'_, PSRAM_MEM_MONITOR_CTRL_SPEC> {
        <crate::BitWriter<'_, PSRAM_MEM_MONITOR_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures psram_mem_monitor registers read permission in ree0 mode.\\\\ 0: can not be read \\\\ 1: can be read \\\\"]
    #[inline(always)]
    pub fn read_ree0_psram_mem_monitor(
        &mut self,
    ) -> crate::BitWriter<'_, PSRAM_MEM_MONITOR_CTRL_SPEC> {
        <crate::BitWriter<'_, PSRAM_MEM_MONITOR_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures psram_mem_monitor registers read permission in ree1 mode.\\\\ 0: can not be read \\\\ 1: can be read \\\\"]
    #[inline(always)]
    pub fn read_ree1_psram_mem_monitor(
        &mut self,
    ) -> crate::BitWriter<'_, PSRAM_MEM_MONITOR_CTRL_SPEC> {
        <crate::BitWriter<'_, PSRAM_MEM_MONITOR_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configures psram_mem_monitor registers read permission in ree2 mode.\\\\ 0: can not be read \\\\ 1: can be read \\\\"]
    #[inline(always)]
    pub fn read_ree2_psram_mem_monitor(
        &mut self,
    ) -> crate::BitWriter<'_, PSRAM_MEM_MONITOR_CTRL_SPEC> {
        <crate::BitWriter<'_, PSRAM_MEM_MONITOR_CTRL_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Configures psram_mem_monitor registers write permission in tee mode.\\\\ 0: can not be write \\\\ 1: can be write \\\\"]
    #[inline(always)]
    pub fn write_tee_psram_mem_monitor(
        &mut self,
    ) -> crate::BitWriter<'_, PSRAM_MEM_MONITOR_CTRL_SPEC> {
        <crate::BitWriter<'_, PSRAM_MEM_MONITOR_CTRL_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Configures psram_mem_monitor registers write permission in ree0 mode.\\\\ 0: can not be write \\\\ 1: can be write \\\\"]
    #[inline(always)]
    pub fn write_ree0_psram_mem_monitor(
        &mut self,
    ) -> crate::BitWriter<'_, PSRAM_MEM_MONITOR_CTRL_SPEC> {
        <crate::BitWriter<'_, PSRAM_MEM_MONITOR_CTRL_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Configures psram_mem_monitor registers write permission in ree1 mode.\\\\ 0: can not be write \\\\ 1: can be write \\\\"]
    #[inline(always)]
    pub fn write_ree1_psram_mem_monitor(
        &mut self,
    ) -> crate::BitWriter<'_, PSRAM_MEM_MONITOR_CTRL_SPEC> {
        <crate::BitWriter<'_, PSRAM_MEM_MONITOR_CTRL_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Configures psram_mem_monitor registers write permission in ree2 mode.\\\\ 0: can not be write \\\\ 1: can be write \\\\"]
    #[inline(always)]
    pub fn write_ree2_psram_mem_monitor(
        &mut self,
    ) -> crate::BitWriter<'_, PSRAM_MEM_MONITOR_CTRL_SPEC> {
        <crate::BitWriter<'_, PSRAM_MEM_MONITOR_CTRL_SPEC>>::new(self, 7)
    }
}
#[doc = "`PSRAM_MEM_MONITOR_CTRL` register"]
pub struct PSRAM_MEM_MONITOR_CTRL_SPEC;
unsafe impl crate::RegisterSpec for PSRAM_MEM_MONITOR_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x11;
}
