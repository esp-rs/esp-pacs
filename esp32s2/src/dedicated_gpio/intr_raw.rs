#[doc = "Register `INTR_RAW` reader"]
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
    #[doc = "This interrupt raw bit turns to high level when dedicated GPIO(0-7) has level/edge change configured by DEDIC_GPIO_INTR_RCGN_REG."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `GPIO0` field.</div>"]
    #[inline(always)]
    pub fn gpio(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 8][n as usize];
        <crate::BitReader>::new(((self.bits >> n) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "This interrupt raw bit turns to high level when dedicated GPIO(0-7) has level/edge change configured by DEDIC_GPIO_INTR_RCGN_REG."]
    #[inline(always)]
    pub fn gpio_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 0, 1, 1, 8)
    }
}
#[doc = "`INTR_RAW` register"]
pub struct INTR_RAW_SPEC;
unsafe impl crate::RegisterSpec for INTR_RAW_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
