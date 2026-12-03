#[doc = "Register `LOG_DATA_MASK` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LOG_DATA_MASK` writer"]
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
    #[doc = "Bits 0:3 - Configures which byte(s) in MEM_MONITOR_LOG_CHECK_DATA_REG to mask.bit\\[0\\]: Configures whether to mask the least significant byte of MEM_MONITOR_LOG_CHECK_DATA_REG.\\\\ 0: Not mask \\\\ 1: Mask\\\\ bit\\[1\\]: Configures whether to mask the second least significant byte of MEM_MONITOR_LOG_CHECK_DATA_REG. \\\\ 0: Not mask \\\\ 1: Mask\\\\ bit\\[2\\]: Configures whether to mask the second most significant byte of MEM_MONITOR_LOG_CHECK_DATA_REG. \\\\ 0: Not mask \\\\ 1: Mask\\\\ bit\\[3\\]: Configures whether to mask the most significant byte of MEM_MONITOR_LOG_CHECK_DATA_REG. \\\\ 0: Not mask \\\\ 1: Mask\\\\"]
    #[inline(always)]
    pub fn log_data_mask(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - Configures which byte(s) in MEM_MONITOR_LOG_CHECK_DATA_REG to mask.bit\\[0\\]: Configures whether to mask the least significant byte of MEM_MONITOR_LOG_CHECK_DATA_REG.\\\\ 0: Not mask \\\\ 1: Mask\\\\ bit\\[1\\]: Configures whether to mask the second least significant byte of MEM_MONITOR_LOG_CHECK_DATA_REG. \\\\ 0: Not mask \\\\ 1: Mask\\\\ bit\\[2\\]: Configures whether to mask the second most significant byte of MEM_MONITOR_LOG_CHECK_DATA_REG. \\\\ 0: Not mask \\\\ 1: Mask\\\\ bit\\[3\\]: Configures whether to mask the most significant byte of MEM_MONITOR_LOG_CHECK_DATA_REG. \\\\ 0: Not mask \\\\ 1: Mask\\\\"]
    #[inline(always)]
    pub fn log_data_mask(&mut self) -> crate::FieldWriter<'_, LOG_DATA_MASK_SPEC, 4> {
        <crate::FieldWriter<'_, LOG_DATA_MASK_SPEC, 4>>::new(self, 0)
    }
}
#[doc = "`LOG_DATA_MASK` register"]
pub struct LOG_DATA_MASK_SPEC;
unsafe impl crate::RegisterSpec for LOG_DATA_MASK_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
