#[doc = "Register `LOG_MEM_ADDR_UPDATE` writer"]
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
    #[doc = "Bit 0 - Configures whether to update the value in MEM_MONITOR_LOG_MEM_START_REG to MEM_MONITOR_LOG_MEM_CURRENT_ADDR_REG.\\raggedright1: Update \\\\ 0: Not update (default) \\\\"]
    #[inline(always)]
    pub fn log_mem_addr_update(&mut self) -> crate::BitWriter<'_, LOG_MEM_ADDR_UPDATE_SPEC> {
        <crate::BitWriter<'_, LOG_MEM_ADDR_UPDATE_SPEC>>::new(self, 0)
    }
}
#[doc = "`LOG_MEM_ADDR_UPDATE` register"]
pub struct LOG_MEM_ADDR_UPDATE_SPEC;
unsafe impl crate::RegisterSpec for LOG_MEM_ADDR_UPDATE_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
