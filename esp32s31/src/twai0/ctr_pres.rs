#[doc = "Register `CTR_PRES` writer"]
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
    #[doc = "Bits 0:8 - Configures the pre-defined value to set the error counter."]
    #[inline(always)]
    pub fn ctpv(&mut self) -> crate::FieldWriter<'_, CTR_PRES_SPEC, 9, u16> {
        <crate::FieldWriter<'_, CTR_PRES_SPEC, 9, u16>>::new(self, 0)
    }
    #[doc = "Bit 9 - Configures whether or not to set the receiver error counter into the value of pre-defined value. 0: invalid 1: set"]
    #[inline(always)]
    pub fn ptx(&mut self) -> crate::BitWriter<'_, CTR_PRES_SPEC> {
        <crate::BitWriter<'_, CTR_PRES_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Configures whether or not to set the transmitter error counter into the value of pre-defined value. 0: invalid 1: set"]
    #[inline(always)]
    pub fn prx(&mut self) -> crate::BitWriter<'_, CTR_PRES_SPEC> {
        <crate::BitWriter<'_, CTR_PRES_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Configures whether or not to erase the error counter of nominal bit time. 0: invalid 1: erase"]
    #[inline(always)]
    pub fn enorm(&mut self) -> crate::BitWriter<'_, CTR_PRES_SPEC> {
        <crate::BitWriter<'_, CTR_PRES_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Configures whether or not to erase the error counter of data bit time. 0: invalid 1: erase"]
    #[inline(always)]
    pub fn efd(&mut self) -> crate::BitWriter<'_, CTR_PRES_SPEC> {
        <crate::BitWriter<'_, CTR_PRES_SPEC>>::new(self, 12)
    }
}
#[doc = "`CTR_PRES` register"]
pub struct CTR_PRES_SPEC;
unsafe impl crate::RegisterSpec for CTR_PRES_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
