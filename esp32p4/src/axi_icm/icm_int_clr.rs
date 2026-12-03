#[doc = "Register `ICM_INT_CLR` writer"]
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
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn dlock_int_clr(&mut self) -> crate::BitWriter<'_, ICM_INT_CLR_SPEC> {
        <crate::BitWriter<'_, ICM_INT_CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn icm_sys_addrhole_int_clr(&mut self) -> crate::BitWriter<'_, ICM_INT_CLR_SPEC> {
        <crate::BitWriter<'_, ICM_INT_CLR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn icm_cpu_addrhole_int_clr(&mut self) -> crate::BitWriter<'_, ICM_INT_CLR_SPEC> {
        <crate::BitWriter<'_, ICM_INT_CLR_SPEC>>::new(self, 2)
    }
}
#[doc = "`ICM_INT_CLR` register"]
pub struct ICM_INT_CLR_SPEC;
unsafe impl crate::RegisterSpec for ICM_INT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
