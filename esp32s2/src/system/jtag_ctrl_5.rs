#[doc = "Register `JTAG_CTRL_5` writer"]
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
    #[doc = "Bits 0:31 - Stores the 160 to 191 bits of the 256 bits register used to cancel the temporary disable of eFuse to JTAG."]
    #[inline(always)]
    pub fn cancel_efuse_disable_jtag_temporary_5(
        &mut self,
    ) -> crate::FieldWriter<'_, JTAG_CTRL_5_SPEC, 32, u32> {
        <crate::FieldWriter<'_, JTAG_CTRL_5_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`JTAG_CTRL_5` register"]
pub struct JTAG_CTRL_5_SPEC;
unsafe impl crate::RegisterSpec for JTAG_CTRL_5_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
