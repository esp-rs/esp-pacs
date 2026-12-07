#[doc = "Register `LOG_MON_ADDR_UPDATE_1` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - Configures the monitored address space of the certain master. Bit\\[0\\]: Configures the address space of from MEM_MONITOR_LOG_MIN_REG to MEM_MONITOR_LOG_MAX_REG as the monitored address space of the DMA_0 bus.1: Update\\\\ 0: Not update\\\\ Bit\\[7:1\\]: Reserved\\\\"]
    #[inline(always)]
    pub fn log_mon_addr_dma_0_update(
        &mut self,
    ) -> crate::FieldWriter<'_, LOG_MON_ADDR_UPDATE_1_SPEC, 8> {
        <crate::FieldWriter<'_, LOG_MON_ADDR_UPDATE_1_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - Configures the monitored address space of the certain master. Bit\\[0\\]: Configures the address space of from MEM_MONITOR_LOG_MIN_REG to MEM_MONITOR_LOG_MAX_REG as the monitored address space of the DMA_1 bus.1: Update\\\\ 0: Not update\\\\ Bit\\[7:1\\]: Reserved\\\\"]
    #[inline(always)]
    pub fn log_mon_addr_dma_1_update(
        &mut self,
    ) -> crate::FieldWriter<'_, LOG_MON_ADDR_UPDATE_1_SPEC, 8> {
        <crate::FieldWriter<'_, LOG_MON_ADDR_UPDATE_1_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - Configures the monitored address space of the certain master. Bit\\[0\\]: Configures the address space of from MEM_MONITOR_LOG_MIN_REG to MEM_MONITOR_LOG_MAX_REG as the monitored address space of the DMA_2 bus.1: Update\\\\ 0: Not update\\\\ Bit\\[7:1\\]: Reserved\\\\"]
    #[inline(always)]
    pub fn log_mon_addr_dma_2_update(
        &mut self,
    ) -> crate::FieldWriter<'_, LOG_MON_ADDR_UPDATE_1_SPEC, 8> {
        <crate::FieldWriter<'_, LOG_MON_ADDR_UPDATE_1_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bits 24:31 - Configures the monitored address space of the certain master. Bit\\[0\\]: Configures the address space of from MEM_MONITOR_LOG_MIN_REG to MEM_MONITOR_LOG_MAX_REG as the monitored address space of the DMA_3 bus.1: Update\\\\ 0: Not update\\\\ Bit\\[7:1\\]: Reserved\\\\"]
    #[inline(always)]
    pub fn log_mon_addr_dma_3_update(
        &mut self,
    ) -> crate::FieldWriter<'_, LOG_MON_ADDR_UPDATE_1_SPEC, 8> {
        <crate::FieldWriter<'_, LOG_MON_ADDR_UPDATE_1_SPEC, 8>>::new(self, 24)
    }
}
#[doc = "`LOG_MON_ADDR_UPDATE_1` register"]
pub struct LOG_MON_ADDR_UPDATE_1_SPEC;
unsafe impl crate::RegisterSpec for LOG_MON_ADDR_UPDATE_1_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
