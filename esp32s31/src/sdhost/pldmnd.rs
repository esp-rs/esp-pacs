#[doc = "Register `PLDMND` writer"]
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
    #[doc = "Bits 0:31 - Poll Demand. If the OWNER bit of a descriptor is not set, the FSM goes to the Suspend state. The host needs to write any value into this register for the IDMAC FSM to resume normal descriptor fetch operation. This is a write only ."]
    #[inline(always)]
    pub fn pd(&mut self) -> crate::FieldWriter<'_, PLDMND_SPEC, 32, u32> {
        <crate::FieldWriter<'_, PLDMND_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`PLDMND` register"]
pub struct PLDMND_SPEC;
unsafe impl crate::RegisterSpec for PLDMND_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
