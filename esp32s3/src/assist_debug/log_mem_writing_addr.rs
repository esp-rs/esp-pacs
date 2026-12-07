#[doc = "Register `LOG_MEM_WRITING_ADDR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:31 - mem current addr, it means next writing addr"]
    #[inline(always)]
    pub fn log_mem_writing_addr(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`LOG_MEM_WRITING_ADDR` register"]
pub struct LOG_MEM_WRITING_ADDR_SPEC;
unsafe impl crate::RegisterSpec for LOG_MEM_WRITING_ADDR_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
