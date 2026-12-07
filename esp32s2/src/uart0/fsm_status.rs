#[doc = "Register `FSM_STATUS` reader"]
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
    #[doc = "Bits 0:3 - This is the status register of the receiver."]
    #[inline(always)]
    pub fn st_urx_out(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - This is the status register of the transmitter."]
    #[inline(always)]
    pub fn st_utx_out(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
}
#[doc = "`FSM_STATUS` register"]
pub struct FSM_STATUS_SPEC;
unsafe impl crate::RegisterSpec for FSM_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
