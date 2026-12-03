#[doc = "Register `FIFO_FLOW_STATUS` reader"]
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
    #[doc = "Bits 0:13 - this field configures the depth of dsi_bridge fifo depth"]
    #[inline(always)]
    pub fn raw_buf_depth(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x3fff) as u16)
    }
}
#[doc = "`FIFO_FLOW_STATUS` register"]
pub struct FIFO_FLOW_STATUS_SPEC;
unsafe impl crate::RegisterSpec for FIFO_FLOW_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
