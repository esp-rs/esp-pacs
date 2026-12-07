#[doc = "Register `MEM_ADDR_UPDATE` writer"]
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
    #[doc = "Bit 0 - Configures whether to update the value of \\hyperref\\[fielddesc:TRACEMEMCURRENTADDR\\]{TRACE_MEM_CURRENT_ADDR} to \\hyperref\\[fielddesc:TRACEMEMSTARTADDR\\]{TRACE_MEM_START_ADDR}.\\\\ 0: Not update\\\\ 1: Update\\\\"]
    #[inline(always)]
    pub fn mem_current_addr_update(&mut self) -> crate::BitWriter<'_, MEM_ADDR_UPDATE_SPEC> {
        <crate::BitWriter<'_, MEM_ADDR_UPDATE_SPEC>>::new(self, 0)
    }
}
#[doc = "`MEM_ADDR_UPDATE` register"]
pub struct MEM_ADDR_UPDATE_SPEC;
unsafe impl crate::RegisterSpec for MEM_ADDR_UPDATE_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
