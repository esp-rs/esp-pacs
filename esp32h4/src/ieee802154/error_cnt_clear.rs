#[doc = "Register `ERROR_CNT_CLEAR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ERROR_CNT_CLEAR` writer"]
#[repr(transparent)]
pub struct W {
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
    pub fn ed_scan_coex_cnt_clear(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn cca_busy_cnt_clear(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn cca_fail_cnt_clear(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn ed_abort_cnt_clear(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn tx_security_error_cnt_clear(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn tx_break_coex_cnt_clear(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn tx_ack_abort_coex_cnt_clear(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn rx_ack_timeout_cnt_clear(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn rx_restart_cnt_clear(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn rx_ack_abort_coex_cnt_clear(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn rx_abort_coex_cnt_clear(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn no_rss_detect_cnt_clear(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn rx_filter_fail_cnt_clear(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn crc_error_cnt_clear(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn sfd_timeout_cnt_clear(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn rx_filter_not_work_cnt_clear(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn rx_preamble_detect_err_cnt_clear(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn ed_scan_coex_cnt_clear(&mut self) -> crate::BitWriter<'_, ERROR_CNT_CLEAR_SPEC> {
        <crate::BitWriter<'_, ERROR_CNT_CLEAR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn cca_busy_cnt_clear(&mut self) -> crate::BitWriter<'_, ERROR_CNT_CLEAR_SPEC> {
        <crate::BitWriter<'_, ERROR_CNT_CLEAR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn cca_fail_cnt_clear(&mut self) -> crate::BitWriter<'_, ERROR_CNT_CLEAR_SPEC> {
        <crate::BitWriter<'_, ERROR_CNT_CLEAR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn ed_abort_cnt_clear(&mut self) -> crate::BitWriter<'_, ERROR_CNT_CLEAR_SPEC> {
        <crate::BitWriter<'_, ERROR_CNT_CLEAR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn tx_security_error_cnt_clear(&mut self) -> crate::BitWriter<'_, ERROR_CNT_CLEAR_SPEC> {
        <crate::BitWriter<'_, ERROR_CNT_CLEAR_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn tx_break_coex_cnt_clear(&mut self) -> crate::BitWriter<'_, ERROR_CNT_CLEAR_SPEC> {
        <crate::BitWriter<'_, ERROR_CNT_CLEAR_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn tx_ack_abort_coex_cnt_clear(&mut self) -> crate::BitWriter<'_, ERROR_CNT_CLEAR_SPEC> {
        <crate::BitWriter<'_, ERROR_CNT_CLEAR_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn rx_ack_timeout_cnt_clear(&mut self) -> crate::BitWriter<'_, ERROR_CNT_CLEAR_SPEC> {
        <crate::BitWriter<'_, ERROR_CNT_CLEAR_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn rx_restart_cnt_clear(&mut self) -> crate::BitWriter<'_, ERROR_CNT_CLEAR_SPEC> {
        <crate::BitWriter<'_, ERROR_CNT_CLEAR_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn rx_ack_abort_coex_cnt_clear(&mut self) -> crate::BitWriter<'_, ERROR_CNT_CLEAR_SPEC> {
        <crate::BitWriter<'_, ERROR_CNT_CLEAR_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn rx_abort_coex_cnt_clear(&mut self) -> crate::BitWriter<'_, ERROR_CNT_CLEAR_SPEC> {
        <crate::BitWriter<'_, ERROR_CNT_CLEAR_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn no_rss_detect_cnt_clear(&mut self) -> crate::BitWriter<'_, ERROR_CNT_CLEAR_SPEC> {
        <crate::BitWriter<'_, ERROR_CNT_CLEAR_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn rx_filter_fail_cnt_clear(&mut self) -> crate::BitWriter<'_, ERROR_CNT_CLEAR_SPEC> {
        <crate::BitWriter<'_, ERROR_CNT_CLEAR_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn crc_error_cnt_clear(&mut self) -> crate::BitWriter<'_, ERROR_CNT_CLEAR_SPEC> {
        <crate::BitWriter<'_, ERROR_CNT_CLEAR_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn sfd_timeout_cnt_clear(&mut self) -> crate::BitWriter<'_, ERROR_CNT_CLEAR_SPEC> {
        <crate::BitWriter<'_, ERROR_CNT_CLEAR_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn rx_filter_not_work_cnt_clear(&mut self) -> crate::BitWriter<'_, ERROR_CNT_CLEAR_SPEC> {
        <crate::BitWriter<'_, ERROR_CNT_CLEAR_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn rx_preamble_detect_err_cnt_clear(
        &mut self,
    ) -> crate::BitWriter<'_, ERROR_CNT_CLEAR_SPEC> {
        <crate::BitWriter<'_, ERROR_CNT_CLEAR_SPEC>>::new(self, 16)
    }
}
#[doc = "`ERROR_CNT_CLEAR` register"]
pub struct ERROR_CNT_CLEAR_SPEC;
unsafe impl crate::RegisterSpec for ERROR_CNT_CLEAR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
