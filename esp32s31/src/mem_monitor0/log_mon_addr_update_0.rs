#[doc = "Register `LOG_MON_ADDR_UPDATE_0` writer"]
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
    #[doc = "Bits 0:7 - Configures the monitored address space of the certain master. Bit\\[0\\]: Configures the address space of from MEM_MONITOR_LOG_MIN_REG to MEM_MONITOR_LOG_MAX_REG as the monitored address space of the HP CPU bus.1: Update\\\\ 0: Not update\\\\ Bit\\[7:1\\]: Reserved\\\\"]
    #[inline(always)]
    pub fn log_mon_addr_core_update(
        &mut self,
    ) -> crate::FieldWriter<'_, LOG_MON_ADDR_UPDATE_0_SPEC, 8> {
        <crate::FieldWriter<'_, LOG_MON_ADDR_UPDATE_0_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bit 31 - Configures the address space of from MEM_MONITOR_LOG_MIN_REG to MEM_MONITOR_LOG_MAX_REG as the monitored address space of all masters.1: Update\\\\ 0: Not update\\\\"]
    #[inline(always)]
    pub fn log_mon_addr_all_update(&mut self) -> crate::BitWriter<'_, LOG_MON_ADDR_UPDATE_0_SPEC> {
        <crate::BitWriter<'_, LOG_MON_ADDR_UPDATE_0_SPEC>>::new(self, 31)
    }
}
#[doc = "`LOG_MON_ADDR_UPDATE_0` register"]
pub struct LOG_MON_ADDR_UPDATE_0_SPEC;
unsafe impl crate::RegisterSpec for LOG_MON_ADDR_UPDATE_0_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
