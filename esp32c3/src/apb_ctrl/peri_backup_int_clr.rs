#[doc = "Register `PERI_BACKUP_INT_CLR` writer"]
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
    #[doc = "Bit 0 - reg_peri_backup_done_int_clr"]
    #[inline(always)]
    pub fn done(&mut self) -> crate::BitWriter1C<'_, PERI_BACKUP_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, PERI_BACKUP_INT_CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - reg_peri_backup_err_int_clr"]
    #[inline(always)]
    pub fn err(&mut self) -> crate::BitWriter1C<'_, PERI_BACKUP_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, PERI_BACKUP_INT_CLR_SPEC>>::new(self, 1)
    }
}
#[doc = "`PERI_BACKUP_INT_CLR` register"]
pub struct PERI_BACKUP_INT_CLR_SPEC;
unsafe impl crate::RegisterSpec for PERI_BACKUP_INT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0x03;
}
