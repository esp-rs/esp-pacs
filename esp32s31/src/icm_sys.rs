#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ptr: *mut u8,
}
unsafe impl Send for RegisterBlock {}
impl RegisterBlock {
    #[doc = "Creates a register block accessor for the given address.\n\n# Safety\n\n`ptr` must point to a register block of this type."]
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr.cast() }
    }
    #[doc = r" Returns the address of the register block."]
    #[inline(always)]
    pub const fn as_ptr(self) -> *mut () {
        self.ptr.cast()
    }
    #[doc = "0x400 - "]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1024).cast()) }
    }
    #[doc = "0x404 - "]
    #[inline(always)]
    pub const fn clk_en(self) -> CLK_EN {
        unsafe { <CLK_EN>::from_ptr(self.ptr.wrapping_add(1028).cast()) }
    }
    #[doc = "0x408 - "]
    #[inline(always)]
    pub const fn interrupt_raw(self) -> INTERRUPT_RAW {
        unsafe { <INTERRUPT_RAW>::from_ptr(self.ptr.wrapping_add(1032).cast()) }
    }
    #[doc = "0x40c - "]
    #[inline(always)]
    pub const fn interrupt_clr(self) -> INTERRUPT_CLR {
        unsafe { <INTERRUPT_CLR>::from_ptr(self.ptr.wrapping_add(1036).cast()) }
    }
    #[doc = "0x410 - "]
    #[inline(always)]
    pub const fn interrupt_ena(self) -> INTERRUPT_ENA {
        unsafe { <INTERRUPT_ENA>::from_ptr(self.ptr.wrapping_add(1040).cast()) }
    }
    #[doc = "0x414 - "]
    #[inline(always)]
    pub const fn interrupt_st(self) -> INTERRUPT_ST {
        unsafe { <INTERRUPT_ST>::from_ptr(self.ptr.wrapping_add(1044).cast()) }
    }
    #[doc = "0x418 - "]
    #[inline(always)]
    pub const fn timeout_max_cnt(self) -> TIMEOUT_MAX_CNT {
        unsafe { <TIMEOUT_MAX_CNT>::from_ptr(self.ptr.wrapping_add(1048).cast()) }
    }
    #[doc = "0x41c - "]
    #[inline(always)]
    pub const fn timeout_info(self) -> TIMEOUT_INFO {
        unsafe { <TIMEOUT_INFO>::from_ptr(self.ptr.wrapping_add(1052).cast()) }
    }
    #[doc = "0x420 - "]
    #[inline(always)]
    pub const fn dec_failure_info(self) -> DEC_FAILURE_INFO {
        unsafe { <DEC_FAILURE_INFO>::from_ptr(self.ptr.wrapping_add(1056).cast()) }
    }
    #[doc = "0x424 - "]
    #[inline(always)]
    pub const fn qos_debug_mst_sel(self) -> QOS_DEBUG_MST_SEL {
        unsafe { <QOS_DEBUG_MST_SEL>::from_ptr(self.ptr.wrapping_add(1060).cast()) }
    }
    #[doc = "0x428 - "]
    #[inline(always)]
    pub const fn mst_arqos_reg0(self) -> MST_ARQOS_REG0 {
        unsafe { <MST_ARQOS_REG0>::from_ptr(self.ptr.wrapping_add(1064).cast()) }
    }
    #[doc = "0x430 - "]
    #[inline(always)]
    pub const fn mst_awqos_reg0(self) -> MST_AWQOS_REG0 {
        unsafe { <MST_AWQOS_REG0>::from_ptr(self.ptr.wrapping_add(1072).cast()) }
    }
    #[doc = "0x480 - "]
    #[inline(always)]
    pub const fn dec_failure_addr(self) -> DEC_FAILURE_ADDR {
        unsafe { <DEC_FAILURE_ADDR>::from_ptr(self.ptr.wrapping_add(1152).cast()) }
    }
    #[doc = "0x484 - "]
    #[inline(always)]
    pub const fn reg_slave_is_secure(self) -> REG_SLAVE_IS_SECURE {
        unsafe { <REG_SLAVE_IS_SECURE>::from_ptr(self.ptr.wrapping_add(1156).cast()) }
    }
    #[doc = "0x488 - "]
    #[inline(always)]
    pub const fn slave_security_override(self) -> SLAVE_SECURITY_OVERRIDE {
        unsafe { <SLAVE_SECURITY_OVERRIDE>::from_ptr(self.ptr.wrapping_add(1160).cast()) }
    }
    #[doc = "0x48c - "]
    #[inline(always)]
    pub const fn master_is_secure(self) -> MASTER_IS_SECURE {
        unsafe { <MASTER_IS_SECURE>::from_ptr(self.ptr.wrapping_add(1164).cast()) }
    }
    #[doc = "0x490 - "]
    #[inline(always)]
    pub const fn master_security_override(self) -> MASTER_SECURITY_OVERRIDE {
        unsafe { <MASTER_SECURITY_OVERRIDE>::from_ptr(self.ptr.wrapping_add(1168).cast()) }
    }
    #[doc = "0x494..0x4ac - "]
    #[inline(always)]
    pub const fn aw_qos_value(self, n: usize) -> AW_QOS_VALUE {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { <AW_QOS_VALUE>::from_ptr(self.ptr.wrapping_add(1172 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x494..0x4ac - "]
    #[inline(always)]
    pub fn aw_qos_value_iter(self) -> crate::ArrayIter<AW_QOS_VALUE> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1172), 4, 6) }
    }
    #[doc = "0x4ac..0x4c4 - "]
    #[inline(always)]
    pub const fn ar_qos_value(self, n: usize) -> AR_QOS_VALUE {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { <AR_QOS_VALUE>::from_ptr(self.ptr.wrapping_add(1196 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x4ac..0x4c4 - "]
    #[inline(always)]
    pub fn ar_qos_value_iter(self) -> crate::ArrayIter<AR_QOS_VALUE> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1196), 4, 6) }
    }
    #[doc = "0x4c4..0x4d0 - "]
    #[inline(always)]
    pub const fn b_prior_value(self, n: usize) -> B_PRIOR_VALUE {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <B_PRIOR_VALUE>::from_ptr(self.ptr.wrapping_add(1220 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x4c4..0x4d0 - "]
    #[inline(always)]
    pub fn b_prior_value_iter(self) -> crate::ArrayIter<B_PRIOR_VALUE> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1220), 4, 3) }
    }
    #[doc = "0x4d0..0x4dc - "]
    #[inline(always)]
    pub const fn r_prior_value(self, n: usize) -> R_PRIOR_VALUE {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <R_PRIOR_VALUE>::from_ptr(self.ptr.wrapping_add(1232 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x4d0..0x4dc - "]
    #[inline(always)]
    pub fn r_prior_value_iter(self) -> crate::ArrayIter<R_PRIOR_VALUE> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1232), 4, 3) }
    }
    #[doc = "0x4dc..0x4f4 - "]
    #[inline(always)]
    pub const fn aw_qos_sel(self, n: usize) -> AW_QOS_SEL {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { <AW_QOS_SEL>::from_ptr(self.ptr.wrapping_add(1244 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x4dc..0x4f4 - "]
    #[inline(always)]
    pub fn aw_qos_sel_iter(self) -> crate::ArrayIter<AW_QOS_SEL> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1244), 4, 6) }
    }
    #[doc = "0x4f4..0x50c - "]
    #[inline(always)]
    pub const fn ar_qos_sel(self, n: usize) -> AR_QOS_SEL {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { <AR_QOS_SEL>::from_ptr(self.ptr.wrapping_add(1268 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x4f4..0x50c - "]
    #[inline(always)]
    pub fn ar_qos_sel_iter(self) -> crate::ArrayIter<AR_QOS_SEL> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1268), 4, 6) }
    }
    #[doc = "0x50c - "]
    #[inline(always)]
    pub const fn aw_qos_recovery(self) -> AW_QOS_RECOVERY {
        unsafe { <AW_QOS_RECOVERY>::from_ptr(self.ptr.wrapping_add(1292).cast()) }
    }
    #[doc = "0x510 - "]
    #[inline(always)]
    pub const fn ar_qos_recovery(self) -> AR_QOS_RECOVERY {
        unsafe { <AR_QOS_RECOVERY>::from_ptr(self.ptr.wrapping_add(1296).cast()) }
    }
    #[doc = "0x514..0x52c - "]
    #[inline(always)]
    pub const fn aw_qos_id_mask(self, n: usize) -> AW_QOS_ID_MASK {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { <AW_QOS_ID_MASK>::from_ptr(self.ptr.wrapping_add(1300 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x514..0x52c - "]
    #[inline(always)]
    pub fn aw_qos_id_mask_iter(self) -> crate::ArrayIter<AW_QOS_ID_MASK> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1300), 4, 6) }
    }
    #[doc = "0x52c..0x544 - "]
    #[inline(always)]
    pub const fn ar_qos_id_mask(self, n: usize) -> AR_QOS_ID_MASK {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { <AR_QOS_ID_MASK>::from_ptr(self.ptr.wrapping_add(1324 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x52c..0x544 - "]
    #[inline(always)]
    pub fn ar_qos_id_mask_iter(self) -> crate::ArrayIter<AR_QOS_ID_MASK> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1324), 4, 6) }
    }
    #[doc = "0x544..0x55c - "]
    #[inline(always)]
    pub const fn aw_qos_id_filter(self, n: usize) -> AW_QOS_ID_FILTER {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { <AW_QOS_ID_FILTER>::from_ptr(self.ptr.wrapping_add(1348 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x544..0x55c - "]
    #[inline(always)]
    pub fn aw_qos_id_filter_iter(self) -> crate::ArrayIter<AW_QOS_ID_FILTER> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1348), 4, 6) }
    }
    #[doc = "0x55c..0x574 - "]
    #[inline(always)]
    pub const fn ar_qos_id_filter(self, n: usize) -> AR_QOS_ID_FILTER {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { <AR_QOS_ID_FILTER>::from_ptr(self.ptr.wrapping_add(1372 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x55c..0x574 - "]
    #[inline(always)]
    pub fn ar_qos_id_filter_iter(self) -> crate::ArrayIter<AR_QOS_ID_FILTER> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1372), 4, 6) }
    }
    #[doc = "0x574..0x58c - "]
    #[inline(always)]
    pub const fn aw_qos_ctrl_cfg(self, n: usize) -> AW_QOS_CTRL_CFG {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { <AW_QOS_CTRL_CFG>::from_ptr(self.ptr.wrapping_add(1396 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x574..0x58c - "]
    #[inline(always)]
    pub fn aw_qos_ctrl_cfg_iter(self) -> crate::ArrayIter<AW_QOS_CTRL_CFG> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1396), 4, 6) }
    }
    #[doc = "0x58c..0x5a4 - "]
    #[inline(always)]
    pub const fn ar_qos_ctrl_cfg(self, n: usize) -> AR_QOS_CTRL_CFG {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { <AR_QOS_CTRL_CFG>::from_ptr(self.ptr.wrapping_add(1420 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x58c..0x5a4 - "]
    #[inline(always)]
    pub fn ar_qos_ctrl_cfg_iter(self) -> crate::ArrayIter<AR_QOS_CTRL_CFG> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1420), 4, 6) }
    }
    #[doc = "0x5a4..0x5bc - "]
    #[inline(always)]
    pub const fn aw_qos_trans_rate(self, n: usize) -> AW_QOS_TRANS_RATE {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { <AW_QOS_TRANS_RATE>::from_ptr(self.ptr.wrapping_add(1444 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x5a4..0x5bc - "]
    #[inline(always)]
    pub fn aw_qos_trans_rate_iter(self) -> crate::ArrayIter<AW_QOS_TRANS_RATE> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1444), 4, 6) }
    }
    #[doc = "0x5bc..0x5d4 - "]
    #[inline(always)]
    pub const fn ar_qos_trans_rate(self, n: usize) -> AR_QOS_TRANS_RATE {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { <AR_QOS_TRANS_RATE>::from_ptr(self.ptr.wrapping_add(1468 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x5bc..0x5d4 - "]
    #[inline(always)]
    pub fn ar_qos_trans_rate_iter(self) -> crate::ArrayIter<AR_QOS_TRANS_RATE> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1468), 4, 6) }
    }
    #[doc = "0x5d4..0x5ec - "]
    #[inline(always)]
    pub const fn aw_qos_peak_rate(self, n: usize) -> AW_QOS_PEAK_RATE {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { <AW_QOS_PEAK_RATE>::from_ptr(self.ptr.wrapping_add(1492 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x5d4..0x5ec - "]
    #[inline(always)]
    pub fn aw_qos_peak_rate_iter(self) -> crate::ArrayIter<AW_QOS_PEAK_RATE> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1492), 4, 6) }
    }
    #[doc = "0x5ec..0x604 - "]
    #[inline(always)]
    pub const fn ar_qos_peak_rate(self, n: usize) -> AR_QOS_PEAK_RATE {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { <AR_QOS_PEAK_RATE>::from_ptr(self.ptr.wrapping_add(1516 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x5ec..0x604 - "]
    #[inline(always)]
    pub fn ar_qos_peak_rate_iter(self) -> crate::ArrayIter<AR_QOS_PEAK_RATE> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1516), 4, 6) }
    }
    #[doc = "0x604..0x61c - "]
    #[inline(always)]
    pub const fn aw_qos_burstiness(self, n: usize) -> AW_QOS_BURSTINESS {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { <AW_QOS_BURSTINESS>::from_ptr(self.ptr.wrapping_add(1540 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x604..0x61c - "]
    #[inline(always)]
    pub fn aw_qos_burstiness_iter(self) -> crate::ArrayIter<AW_QOS_BURSTINESS> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1540), 4, 6) }
    }
    #[doc = "0x61c..0x634 - "]
    #[inline(always)]
    pub const fn ar_qos_burstiness(self, n: usize) -> AR_QOS_BURSTINESS {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { <AR_QOS_BURSTINESS>::from_ptr(self.ptr.wrapping_add(1564 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x61c..0x634 - "]
    #[inline(always)]
    pub fn ar_qos_burstiness_iter(self) -> crate::ArrayIter<AR_QOS_BURSTINESS> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1564), 4, 6) }
    }
    #[doc = "0x634..0x64c - "]
    #[inline(always)]
    pub const fn aw_qos_cfg_vlu(self, n: usize) -> AW_QOS_CFG_VLU {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { <AW_QOS_CFG_VLU>::from_ptr(self.ptr.wrapping_add(1588 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x634..0x64c - "]
    #[inline(always)]
    pub fn aw_qos_cfg_vlu_iter(self) -> crate::ArrayIter<AW_QOS_CFG_VLU> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1588), 4, 6) }
    }
    #[doc = "0x64c..0x664 - "]
    #[inline(always)]
    pub const fn ar_qos_cfg_vlu(self, n: usize) -> AR_QOS_CFG_VLU {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { <AR_QOS_CFG_VLU>::from_ptr(self.ptr.wrapping_add(1612 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x64c..0x664 - "]
    #[inline(always)]
    pub fn ar_qos_cfg_vlu_iter(self) -> crate::ArrayIter<AR_QOS_CFG_VLU> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1612), 4, 6) }
    }
    #[doc = "0x664..0x67c - "]
    #[inline(always)]
    pub const fn aw_qos_dly_thr0(self, n: usize) -> AW_QOS_DLY_THR0 {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { <AW_QOS_DLY_THR0>::from_ptr(self.ptr.wrapping_add(1636 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x664..0x67c - "]
    #[inline(always)]
    pub fn aw_qos_dly_thr0_iter(self) -> crate::ArrayIter<AW_QOS_DLY_THR0> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1636), 4, 6) }
    }
    #[doc = "0x67c..0x694 - "]
    #[inline(always)]
    pub const fn aw_qos_dly_thr1(self, n: usize) -> AW_QOS_DLY_THR1 {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { <AW_QOS_DLY_THR1>::from_ptr(self.ptr.wrapping_add(1660 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x67c..0x694 - "]
    #[inline(always)]
    pub fn aw_qos_dly_thr1_iter(self) -> crate::ArrayIter<AW_QOS_DLY_THR1> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1660), 4, 6) }
    }
    #[doc = "0x694..0x6ac - "]
    #[inline(always)]
    pub const fn aw_qos_dly_thr2(self, n: usize) -> AW_QOS_DLY_THR2 {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { <AW_QOS_DLY_THR2>::from_ptr(self.ptr.wrapping_add(1684 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x694..0x6ac - "]
    #[inline(always)]
    pub fn aw_qos_dly_thr2_iter(self) -> crate::ArrayIter<AW_QOS_DLY_THR2> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1684), 4, 6) }
    }
    #[doc = "0x6ac..0x6c4 - "]
    #[inline(always)]
    pub const fn aw_qos_dly_thr3(self, n: usize) -> AW_QOS_DLY_THR3 {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { <AW_QOS_DLY_THR3>::from_ptr(self.ptr.wrapping_add(1708 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x6ac..0x6c4 - "]
    #[inline(always)]
    pub fn aw_qos_dly_thr3_iter(self) -> crate::ArrayIter<AW_QOS_DLY_THR3> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1708), 4, 6) }
    }
    #[doc = "0x6c4..0x6dc - "]
    #[inline(always)]
    pub const fn ar_qos_dly_thr0(self, n: usize) -> AR_QOS_DLY_THR0 {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { <AR_QOS_DLY_THR0>::from_ptr(self.ptr.wrapping_add(1732 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x6c4..0x6dc - "]
    #[inline(always)]
    pub fn ar_qos_dly_thr0_iter(self) -> crate::ArrayIter<AR_QOS_DLY_THR0> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1732), 4, 6) }
    }
    #[doc = "0x6dc..0x6f4 - "]
    #[inline(always)]
    pub const fn ar_qos_dly_thr1(self, n: usize) -> AR_QOS_DLY_THR1 {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { <AR_QOS_DLY_THR1>::from_ptr(self.ptr.wrapping_add(1756 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x6dc..0x6f4 - "]
    #[inline(always)]
    pub fn ar_qos_dly_thr1_iter(self) -> crate::ArrayIter<AR_QOS_DLY_THR1> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1756), 4, 6) }
    }
    #[doc = "0x6f4..0x70c - "]
    #[inline(always)]
    pub const fn ar_qos_dly_thr2(self, n: usize) -> AR_QOS_DLY_THR2 {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { <AR_QOS_DLY_THR2>::from_ptr(self.ptr.wrapping_add(1780 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x6f4..0x70c - "]
    #[inline(always)]
    pub fn ar_qos_dly_thr2_iter(self) -> crate::ArrayIter<AR_QOS_DLY_THR2> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1780), 4, 6) }
    }
    #[doc = "0x70c..0x724 - "]
    #[inline(always)]
    pub const fn ar_qos_dly_thr3(self, n: usize) -> AR_QOS_DLY_THR3 {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { <AR_QOS_DLY_THR3>::from_ptr(self.ptr.wrapping_add(1804 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x70c..0x724 - "]
    #[inline(always)]
    pub fn ar_qos_dly_thr3_iter(self) -> crate::ArrayIter<AR_QOS_DLY_THR3> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1804), 4, 6) }
    }
    #[doc = "0x724..0x73c - "]
    #[inline(always)]
    pub const fn aw_qos_bur_len_thr(self, n: usize) -> AW_QOS_BUR_LEN_THR {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { <AW_QOS_BUR_LEN_THR>::from_ptr(self.ptr.wrapping_add(1828 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x724..0x73c - "]
    #[inline(always)]
    pub fn aw_qos_bur_len_thr_iter(self) -> crate::ArrayIter<AW_QOS_BUR_LEN_THR> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1828), 4, 6) }
    }
    #[doc = "0x73c..0x754 - "]
    #[inline(always)]
    pub const fn ar_qos_bur_len_thr(self, n: usize) -> AR_QOS_BUR_LEN_THR {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { <AR_QOS_BUR_LEN_THR>::from_ptr(self.ptr.wrapping_add(1852 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x73c..0x754 - "]
    #[inline(always)]
    pub fn ar_qos_bur_len_thr_iter(self) -> crate::ArrayIter<AR_QOS_BUR_LEN_THR> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1852), 4, 6) }
    }
    #[doc = "0x754..0x76c - "]
    #[inline(always)]
    pub const fn aw_qos_dbg_tk_thr(self, n: usize) -> AW_QOS_DBG_TK_THR {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { <AW_QOS_DBG_TK_THR>::from_ptr(self.ptr.wrapping_add(1876 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x754..0x76c - "]
    #[inline(always)]
    pub fn aw_qos_dbg_tk_thr_iter(self) -> crate::ArrayIter<AW_QOS_DBG_TK_THR> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1876), 4, 6) }
    }
    #[doc = "0x76c..0x784 - "]
    #[inline(always)]
    pub const fn ar_qos_dbg_tk_thr(self, n: usize) -> AR_QOS_DBG_TK_THR {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { <AR_QOS_DBG_TK_THR>::from_ptr(self.ptr.wrapping_add(1900 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x76c..0x784 - "]
    #[inline(always)]
    pub fn ar_qos_dbg_tk_thr_iter(self) -> crate::ArrayIter<AR_QOS_DBG_TK_THR> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1900), 4, 6) }
    }
    #[doc = "0x784..0x790 - "]
    #[inline(always)]
    pub const fn max_ost_aw_s(self, n: usize) -> MAX_OST_AW_S {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <MAX_OST_AW_S>::from_ptr(self.ptr.wrapping_add(1924 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x784..0x790 - "]
    #[inline(always)]
    pub fn max_ost_aw_s_iter(self) -> crate::ArrayIter<MAX_OST_AW_S> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1924), 4, 3) }
    }
    #[doc = "0x790..0x79c - "]
    #[inline(always)]
    pub const fn max_ost_ar_s(self, n: usize) -> MAX_OST_AR_S {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <MAX_OST_AR_S>::from_ptr(self.ptr.wrapping_add(1936 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x790..0x79c - "]
    #[inline(always)]
    pub fn max_ost_ar_s_iter(self) -> crate::ArrayIter<MAX_OST_AR_S> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1936), 4, 3) }
    }
    #[doc = "0x79c - "]
    #[inline(always)]
    pub const fn aw_qos_peak_rate_mode(self) -> AW_QOS_PEAK_RATE_MODE {
        unsafe { <AW_QOS_PEAK_RATE_MODE>::from_ptr(self.ptr.wrapping_add(1948).cast()) }
    }
    #[doc = "0x7a0 - "]
    #[inline(always)]
    pub const fn ar_qos_peak_rate_mode(self) -> AR_QOS_PEAK_RATE_MODE {
        unsafe { <AR_QOS_PEAK_RATE_MODE>::from_ptr(self.ptr.wrapping_add(1952).cast()) }
    }
}
#[doc = "Read-write, reset value `0x015f_ba94`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = ""]
pub mod date;
#[doc = "Read-write, reset value `0`. Fields: [`R`](clk_en::R), [`W`](clk_en::W)."]
pub type CLK_EN = crate::Reg<clk_en::CLK_EN_SPEC>;
#[doc = ""]
pub mod clk_en;
#[doc = "Read-write, reset value `0`. Fields: [`R`](interrupt_raw::R), [`W`](interrupt_raw::W)."]
pub type INTERRUPT_RAW = crate::Reg<interrupt_raw::INTERRUPT_RAW_SPEC>;
#[doc = ""]
pub mod interrupt_raw;
#[doc = "Write-only, reset value `0`. Fields: [`W`](interrupt_clr::W)."]
pub type INTERRUPT_CLR = crate::Reg<interrupt_clr::INTERRUPT_CLR_SPEC>;
#[doc = ""]
pub mod interrupt_clr;
#[doc = "Read-write, reset value `0`. Fields: [`R`](interrupt_ena::R), [`W`](interrupt_ena::W)."]
pub type INTERRUPT_ENA = crate::Reg<interrupt_ena::INTERRUPT_ENA_SPEC>;
#[doc = ""]
pub mod interrupt_ena;
#[doc = "Read-only, reset value `0`. Fields: [`R`](interrupt_st::R)."]
pub type INTERRUPT_ST = crate::Reg<interrupt_st::INTERRUPT_ST_SPEC>;
#[doc = ""]
pub mod interrupt_st;
#[doc = "Read-write, reset value `0xffff_ffff`. Fields: [`R`](timeout_max_cnt::R), [`W`](timeout_max_cnt::W)."]
pub type TIMEOUT_MAX_CNT = crate::Reg<timeout_max_cnt::TIMEOUT_MAX_CNT_SPEC>;
#[doc = ""]
pub mod timeout_max_cnt;
#[doc = "Read-only, reset value `0`. Fields: [`R`](timeout_info::R)."]
pub type TIMEOUT_INFO = crate::Reg<timeout_info::TIMEOUT_INFO_SPEC>;
#[doc = ""]
pub mod timeout_info;
#[doc = "Read-write, reset value `0`. Fields: [`R`](dec_failure_info::R), [`W`](dec_failure_info::W)."]
pub type DEC_FAILURE_INFO = crate::Reg<dec_failure_info::DEC_FAILURE_INFO_SPEC>;
#[doc = ""]
pub mod dec_failure_info;
#[doc = "Read-write, reset value `0`. Fields: [`R`](qos_debug_mst_sel::R), [`W`](qos_debug_mst_sel::W)."]
pub type QOS_DEBUG_MST_SEL = crate::Reg<qos_debug_mst_sel::QOS_DEBUG_MST_SEL_SPEC>;
#[doc = ""]
pub mod qos_debug_mst_sel;
#[doc = "Read-write, reset value `0`. Fields: [`R`](mst_arqos_reg0::R), [`W`](mst_arqos_reg0::W)."]
pub type MST_ARQOS_REG0 = crate::Reg<mst_arqos_reg0::MST_ARQOS_REG0_SPEC>;
#[doc = ""]
pub mod mst_arqos_reg0;
#[doc = "Read-write, reset value `0`. Fields: [`R`](mst_awqos_reg0::R), [`W`](mst_awqos_reg0::W)."]
pub type MST_AWQOS_REG0 = crate::Reg<mst_awqos_reg0::MST_AWQOS_REG0_SPEC>;
#[doc = ""]
pub mod mst_awqos_reg0;
#[doc = "Read-only, reset value `0`. Fields: [`R`](dec_failure_addr::R)."]
pub type DEC_FAILURE_ADDR = crate::Reg<dec_failure_addr::DEC_FAILURE_ADDR_SPEC>;
#[doc = ""]
pub mod dec_failure_addr;
#[doc = "Read-write, reset value `0`. Fields: [`R`](reg_slave_is_secure::R), [`W`](reg_slave_is_secure::W)."]
pub type REG_SLAVE_IS_SECURE = crate::Reg<reg_slave_is_secure::REG_SLAVE_IS_SECURE_SPEC>;
#[doc = ""]
pub mod reg_slave_is_secure;
#[doc = "Read-write, reset value `0`. Fields: [`R`](slave_security_override::R), [`W`](slave_security_override::W)."]
pub type SLAVE_SECURITY_OVERRIDE =
    crate::Reg<slave_security_override::SLAVE_SECURITY_OVERRIDE_SPEC>;
#[doc = ""]
pub mod slave_security_override;
#[doc = "Read-write, reset value `0`. Fields: [`R`](master_is_secure::R), [`W`](master_is_secure::W)."]
pub type MASTER_IS_SECURE = crate::Reg<master_is_secure::MASTER_IS_SECURE_SPEC>;
#[doc = ""]
pub mod master_is_secure;
#[doc = "Read-write, reset value `0`. Fields: [`R`](master_security_override::R), [`W`](master_security_override::W)."]
pub type MASTER_SECURITY_OVERRIDE =
    crate::Reg<master_security_override::MASTER_SECURITY_OVERRIDE_SPEC>;
#[doc = ""]
pub mod master_security_override;
#[doc = "Read-write, reset value `0`. Fields: [`R`](aw_qos_value::R), [`W`](aw_qos_value::W)."]
pub type AW_QOS_VALUE = crate::Reg<aw_qos_value::AW_QOS_VALUE_SPEC>;
#[doc = ""]
pub mod aw_qos_value;
#[doc = "Read-write, reset value `0`. Fields: [`R`](ar_qos_value::R), [`W`](ar_qos_value::W)."]
pub type AR_QOS_VALUE = crate::Reg<ar_qos_value::AR_QOS_VALUE_SPEC>;
#[doc = ""]
pub mod ar_qos_value;
#[doc = "Read-write, reset value `0`. Fields: [`R`](b_prior_value::R), [`W`](b_prior_value::W)."]
pub type B_PRIOR_VALUE = crate::Reg<b_prior_value::B_PRIOR_VALUE_SPEC>;
#[doc = ""]
pub mod b_prior_value;
#[doc = "Read-write, reset value `0`. Fields: [`R`](r_prior_value::R), [`W`](r_prior_value::W)."]
pub type R_PRIOR_VALUE = crate::Reg<r_prior_value::R_PRIOR_VALUE_SPEC>;
#[doc = ""]
pub mod r_prior_value;
#[doc = "Read-write, reset value `0`. Fields: [`R`](aw_qos_sel::R), [`W`](aw_qos_sel::W)."]
pub type AW_QOS_SEL = crate::Reg<aw_qos_sel::AW_QOS_SEL_SPEC>;
#[doc = ""]
pub mod aw_qos_sel;
#[doc = "Read-write, reset value `0`. Fields: [`R`](ar_qos_sel::R), [`W`](ar_qos_sel::W)."]
pub type AR_QOS_SEL = crate::Reg<ar_qos_sel::AR_QOS_SEL_SPEC>;
#[doc = ""]
pub mod ar_qos_sel;
#[doc = "Read-write, reset value `0`. Fields: [`R`](aw_qos_recovery::R), [`W`](aw_qos_recovery::W)."]
pub type AW_QOS_RECOVERY = crate::Reg<aw_qos_recovery::AW_QOS_RECOVERY_SPEC>;
#[doc = ""]
pub mod aw_qos_recovery;
#[doc = "Read-write, reset value `0`. Fields: [`R`](ar_qos_recovery::R), [`W`](ar_qos_recovery::W)."]
pub type AR_QOS_RECOVERY = crate::Reg<ar_qos_recovery::AR_QOS_RECOVERY_SPEC>;
#[doc = ""]
pub mod ar_qos_recovery;
#[doc = "Read-write, reset value `0x0f`. Fields: [`R`](aw_qos_id_mask::R), [`W`](aw_qos_id_mask::W)."]
pub type AW_QOS_ID_MASK = crate::Reg<aw_qos_id_mask::AW_QOS_ID_MASK_SPEC>;
#[doc = ""]
pub mod aw_qos_id_mask;
#[doc = "Read-write, reset value `0x0f`. Fields: [`R`](ar_qos_id_mask::R), [`W`](ar_qos_id_mask::W)."]
pub type AR_QOS_ID_MASK = crate::Reg<ar_qos_id_mask::AR_QOS_ID_MASK_SPEC>;
#[doc = ""]
pub mod ar_qos_id_mask;
#[doc = "Read-write, reset value `0x0f`. Fields: [`R`](aw_qos_id_filter::R), [`W`](aw_qos_id_filter::W)."]
pub type AW_QOS_ID_FILTER = crate::Reg<aw_qos_id_filter::AW_QOS_ID_FILTER_SPEC>;
#[doc = ""]
pub mod aw_qos_id_filter;
#[doc = "Read-write, reset value `0x0f`. Fields: [`R`](ar_qos_id_filter::R), [`W`](ar_qos_id_filter::W)."]
pub type AR_QOS_ID_FILTER = crate::Reg<ar_qos_id_filter::AR_QOS_ID_FILTER_SPEC>;
#[doc = ""]
pub mod ar_qos_id_filter;
#[doc = "Read-write, reset value `0x2010`. Fields: [`R`](aw_qos_ctrl_cfg::R), [`W`](aw_qos_ctrl_cfg::W)."]
pub type AW_QOS_CTRL_CFG = crate::Reg<aw_qos_ctrl_cfg::AW_QOS_CTRL_CFG_SPEC>;
#[doc = ""]
pub mod aw_qos_ctrl_cfg;
#[doc = "Read-write, reset value `0x2010`. Fields: [`R`](ar_qos_ctrl_cfg::R), [`W`](ar_qos_ctrl_cfg::W)."]
pub type AR_QOS_CTRL_CFG = crate::Reg<ar_qos_ctrl_cfg::AR_QOS_CTRL_CFG_SPEC>;
#[doc = ""]
pub mod ar_qos_ctrl_cfg;
#[doc = "Read-write, reset value `0x3008`. Fields: [`R`](aw_qos_trans_rate::R), [`W`](aw_qos_trans_rate::W)."]
pub type AW_QOS_TRANS_RATE = crate::Reg<aw_qos_trans_rate::AW_QOS_TRANS_RATE_SPEC>;
#[doc = ""]
pub mod aw_qos_trans_rate;
#[doc = "Read-write, reset value `0x3008`. Fields: [`R`](ar_qos_trans_rate::R), [`W`](ar_qos_trans_rate::W)."]
pub type AR_QOS_TRANS_RATE = crate::Reg<ar_qos_trans_rate::AR_QOS_TRANS_RATE_SPEC>;
#[doc = ""]
pub mod ar_qos_trans_rate;
#[doc = "Read-write, reset value `0`. Fields: [`R`](aw_qos_peak_rate::R), [`W`](aw_qos_peak_rate::W)."]
pub type AW_QOS_PEAK_RATE = crate::Reg<aw_qos_peak_rate::AW_QOS_PEAK_RATE_SPEC>;
#[doc = ""]
pub mod aw_qos_peak_rate;
#[doc = "Read-write, reset value `0`. Fields: [`R`](ar_qos_peak_rate::R), [`W`](ar_qos_peak_rate::W)."]
pub type AR_QOS_PEAK_RATE = crate::Reg<ar_qos_peak_rate::AR_QOS_PEAK_RATE_SPEC>;
#[doc = ""]
pub mod ar_qos_peak_rate;
#[doc = "Read-write, reset value `0x80`. Fields: [`R`](aw_qos_burstiness::R), [`W`](aw_qos_burstiness::W)."]
pub type AW_QOS_BURSTINESS = crate::Reg<aw_qos_burstiness::AW_QOS_BURSTINESS_SPEC>;
#[doc = ""]
pub mod aw_qos_burstiness;
#[doc = "Read-write, reset value `0x80`. Fields: [`R`](ar_qos_burstiness::R), [`W`](ar_qos_burstiness::W)."]
pub type AR_QOS_BURSTINESS = crate::Reg<ar_qos_burstiness::AR_QOS_BURSTINESS_SPEC>;
#[doc = ""]
pub mod ar_qos_burstiness;
#[doc = "Read-write, reset value `0xda62`. Fields: [`R`](aw_qos_cfg_vlu::R), [`W`](aw_qos_cfg_vlu::W)."]
pub type AW_QOS_CFG_VLU = crate::Reg<aw_qos_cfg_vlu::AW_QOS_CFG_VLU_SPEC>;
#[doc = ""]
pub mod aw_qos_cfg_vlu;
#[doc = "Read-write, reset value `0xda62`. Fields: [`R`](ar_qos_cfg_vlu::R), [`W`](ar_qos_cfg_vlu::W)."]
pub type AR_QOS_CFG_VLU = crate::Reg<ar_qos_cfg_vlu::AR_QOS_CFG_VLU_SPEC>;
#[doc = ""]
pub mod ar_qos_cfg_vlu;
#[doc = "Read-write, reset value `0x20`. Fields: [`R`](aw_qos_dly_thr0::R), [`W`](aw_qos_dly_thr0::W)."]
pub type AW_QOS_DLY_THR0 = crate::Reg<aw_qos_dly_thr0::AW_QOS_DLY_THR0_SPEC>;
#[doc = ""]
pub mod aw_qos_dly_thr0;
#[doc = "Read-write, reset value `0xa0`. Fields: [`R`](aw_qos_dly_thr1::R), [`W`](aw_qos_dly_thr1::W)."]
pub type AW_QOS_DLY_THR1 = crate::Reg<aw_qos_dly_thr1::AW_QOS_DLY_THR1_SPEC>;
#[doc = ""]
pub mod aw_qos_dly_thr1;
#[doc = "Read-write, reset value `0x01a0`. Fields: [`R`](aw_qos_dly_thr2::R), [`W`](aw_qos_dly_thr2::W)."]
pub type AW_QOS_DLY_THR2 = crate::Reg<aw_qos_dly_thr2::AW_QOS_DLY_THR2_SPEC>;
#[doc = ""]
pub mod aw_qos_dly_thr2;
#[doc = "Read-write, reset value `0x03a0`. Fields: [`R`](aw_qos_dly_thr3::R), [`W`](aw_qos_dly_thr3::W)."]
pub type AW_QOS_DLY_THR3 = crate::Reg<aw_qos_dly_thr3::AW_QOS_DLY_THR3_SPEC>;
#[doc = ""]
pub mod aw_qos_dly_thr3;
#[doc = "Read-write, reset value `0x20`. Fields: [`R`](ar_qos_dly_thr0::R), [`W`](ar_qos_dly_thr0::W)."]
pub type AR_QOS_DLY_THR0 = crate::Reg<ar_qos_dly_thr0::AR_QOS_DLY_THR0_SPEC>;
#[doc = ""]
pub mod ar_qos_dly_thr0;
#[doc = "Read-write, reset value `0xa0`. Fields: [`R`](ar_qos_dly_thr1::R), [`W`](ar_qos_dly_thr1::W)."]
pub type AR_QOS_DLY_THR1 = crate::Reg<ar_qos_dly_thr1::AR_QOS_DLY_THR1_SPEC>;
#[doc = ""]
pub mod ar_qos_dly_thr1;
#[doc = "Read-write, reset value `0x01a0`. Fields: [`R`](ar_qos_dly_thr2::R), [`W`](ar_qos_dly_thr2::W)."]
pub type AR_QOS_DLY_THR2 = crate::Reg<ar_qos_dly_thr2::AR_QOS_DLY_THR2_SPEC>;
#[doc = ""]
pub mod ar_qos_dly_thr2;
#[doc = "Read-write, reset value `0x03a0`. Fields: [`R`](ar_qos_dly_thr3::R), [`W`](ar_qos_dly_thr3::W)."]
pub type AR_QOS_DLY_THR3 = crate::Reg<ar_qos_dly_thr3::AR_QOS_DLY_THR3_SPEC>;
#[doc = ""]
pub mod ar_qos_dly_thr3;
#[doc = "Read-write, reset value `0x40`. Fields: [`R`](aw_qos_bur_len_thr::R), [`W`](aw_qos_bur_len_thr::W)."]
pub type AW_QOS_BUR_LEN_THR = crate::Reg<aw_qos_bur_len_thr::AW_QOS_BUR_LEN_THR_SPEC>;
#[doc = ""]
pub mod aw_qos_bur_len_thr;
#[doc = "Read-write, reset value `0x40`. Fields: [`R`](ar_qos_bur_len_thr::R), [`W`](ar_qos_bur_len_thr::W)."]
pub type AR_QOS_BUR_LEN_THR = crate::Reg<ar_qos_bur_len_thr::AR_QOS_BUR_LEN_THR_SPEC>;
#[doc = ""]
pub mod ar_qos_bur_len_thr;
#[doc = "Read-write, reset value `0x10`. Fields: [`R`](aw_qos_dbg_tk_thr::R), [`W`](aw_qos_dbg_tk_thr::W)."]
pub type AW_QOS_DBG_TK_THR = crate::Reg<aw_qos_dbg_tk_thr::AW_QOS_DBG_TK_THR_SPEC>;
#[doc = ""]
pub mod aw_qos_dbg_tk_thr;
#[doc = "Read-write, reset value `0x10`. Fields: [`R`](ar_qos_dbg_tk_thr::R), [`W`](ar_qos_dbg_tk_thr::W)."]
pub type AR_QOS_DBG_TK_THR = crate::Reg<ar_qos_dbg_tk_thr::AR_QOS_DBG_TK_THR_SPEC>;
#[doc = ""]
pub mod ar_qos_dbg_tk_thr;
#[doc = "Read-write, reset value `0x0f`. Fields: [`R`](max_ost_aw_s::R), [`W`](max_ost_aw_s::W)."]
pub type MAX_OST_AW_S = crate::Reg<max_ost_aw_s::MAX_OST_AW_S_SPEC>;
#[doc = ""]
pub mod max_ost_aw_s;
#[doc = "Read-write, reset value `0x0f`. Fields: [`R`](max_ost_ar_s::R), [`W`](max_ost_ar_s::W)."]
pub type MAX_OST_AR_S = crate::Reg<max_ost_ar_s::MAX_OST_AR_S_SPEC>;
#[doc = ""]
pub mod max_ost_ar_s;
#[doc = "Read-write, reset value `0`. Fields: [`R`](aw_qos_peak_rate_mode::R), [`W`](aw_qos_peak_rate_mode::W)."]
pub type AW_QOS_PEAK_RATE_MODE = crate::Reg<aw_qos_peak_rate_mode::AW_QOS_PEAK_RATE_MODE_SPEC>;
#[doc = ""]
pub mod aw_qos_peak_rate_mode;
#[doc = "Read-write, reset value `0`. Fields: [`R`](ar_qos_peak_rate_mode::R), [`W`](ar_qos_peak_rate_mode::W)."]
pub type AR_QOS_PEAK_RATE_MODE = crate::Reg<ar_qos_peak_rate_mode::AR_QOS_PEAK_RATE_MODE_SPEC>;
#[doc = ""]
pub mod ar_qos_peak_rate_mode;
