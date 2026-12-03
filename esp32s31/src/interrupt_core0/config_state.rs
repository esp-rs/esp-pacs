#[doc = "Register `CONFIG_STATE` reader"]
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
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn sig_idx_assert_s_err(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn sig_idx_assert_m_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
#[doc = "`CONFIG_STATE` register"]
pub struct CONFIG_STATE_SPEC;
unsafe impl crate::RegisterSpec for CONFIG_STATE_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
