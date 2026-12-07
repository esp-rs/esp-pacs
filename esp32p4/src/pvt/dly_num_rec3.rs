#[doc = "Register `DLY_NUM_REC3` reader"]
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
    #[doc = "Bits 0:7 - needs field desc"]
    #[inline(always)]
    pub fn site3_delay_num_vt0_max_record(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - needs field desc"]
    #[inline(always)]
    pub fn site3_delay_num_vt1_max_record(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - needs field desc"]
    #[inline(always)]
    pub fn site3_delay_num_vt2_max_record(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - needs field desc"]
    #[inline(always)]
    pub fn site3_delay_num_vt3_max_record(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0xff) as u8)
    }
}
#[doc = "`DLY_NUM_REC3` register"]
pub struct DLY_NUM_REC3_SPEC;
unsafe impl crate::RegisterSpec for DLY_NUM_REC3_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
