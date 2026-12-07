#[doc = "Register `PRESENT_STATE1` reader"]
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
    #[doc = "Bits 0:15 - Present transfer data byte cnt: tx data byte cnt if write rx data byte cnt if read ibi data byte cnt if IBI handle."]
    #[inline(always)]
    pub fn data_byte_cnt(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "`PRESENT_STATE1` register"]
pub struct PRESENT_STATE1_SPEC;
unsafe impl crate::RegisterSpec for PRESENT_STATE1_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
