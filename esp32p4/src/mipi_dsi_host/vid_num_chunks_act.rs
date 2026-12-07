#[doc = "Register `VID_NUM_CHUNKS_ACT` reader"]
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
    #[doc = "Bits 0:12 - NA"]
    #[inline(always)]
    pub fn vid_num_chunks_act(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x1fff) as u16)
    }
}
#[doc = "`VID_NUM_CHUNKS_ACT` register"]
pub struct VID_NUM_CHUNKS_ACT_SPEC;
unsafe impl crate::RegisterSpec for VID_NUM_CHUNKS_ACT_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
