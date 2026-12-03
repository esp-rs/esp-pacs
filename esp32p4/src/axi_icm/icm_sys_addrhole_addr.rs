#[doc = "Register `ICM_SYS_ADDRHOLE_ADDR` reader"]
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
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn icm_sys_addrhole_addr(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`ICM_SYS_ADDRHOLE_ADDR` register"]
pub struct ICM_SYS_ADDRHOLE_ADDR_SPEC;
unsafe impl crate::RegisterSpec for ICM_SYS_ADDRHOLE_ADDR_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
