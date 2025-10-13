use crate::mem::phys_to_virt;
use memory_addr::PhysAddr;
use kspin::SpinNoIrq;

use super::fcan::*;

const CAN0_BASE: PhysAddr = pa!(axconfig::devices::CAN0_PADDR);  // 根据实际地址修改0x2800A000
const CAN1_BASE: PhysAddr = pa!(0x2800B000);  // 根据实际地址修改

pub static CAN0: SpinNoIrq<FCanCtrl> = SpinNoIrq::new(FCanCtrl::new(phys_to_virt(CAN0_BASE).as_mut_ptr(), 0));
pub static CAN1: SpinNoIrq<FCanCtrl> = SpinNoIrq::new(FCanCtrl::new(phys_to_virt(CAN1_BASE).as_mut_ptr(), 1));

pub fn init_can() {
    info!("Initializing CAN controllers...");
    
    // Initialize CAN0
    let can0_res = CAN0.lock().init();
    if let Ok(_) = can0_res {
        info!("CAN0 initialized successfully");
    } else {
        error!("Failed to initialize CAN0");
    }
    info!("CAN init ok =============== start init baudrate");
    CAN0.lock().set_enable(false);
    info!("CAN0 disabled for configuration");
    CAN0.lock().set_canfd_enable(false);


    let arb_cfg = FCanBaudrateConfig {
        segment: FCanSegmentType::Arbitration,
        auto_calc: true,
        baudrate: 1_000_000,
        
        sample_point: 0,
        prop_seg: 0,         // 不能为0，最小值为1
        phase_seg1: 0,       // 采样点70%: (1+1+5)/10=70%
        phase_seg2: 0,       // 剩余时间量子
        sjw: 0,              // 同步跳跃宽度
        brp: 0,              // 50MHz/(5×10) = 1Mbps
        
    };
    CAN0.lock().set_baudrate(&arb_cfg).ok();

    // 设置数据段波特率 1000000 (系统时钟50MHz)
    let dat_cfg = FCanBaudrateConfig {
        segment: FCanSegmentType::Data,
        auto_calc: true,
        baudrate: 1_000_000,
        sample_point: 0,
        prop_seg: 0,         // 不能为0，最小值为1
        phase_seg1: 0,       // 采样点70%: (1+1+5)/10=70%
        phase_seg2: 0,       // 剩余时间量子
        sjw: 0,              // 同步跳跃宽度
        brp: 0,              // 50MHz/(5×10) = 1Mbps
    };
    CAN0.lock().set_baudrate(&dat_cfg).ok();

    info!("CAN0 baudrate set: arbitration {}, data {}", arb_cfg.baudrate, dat_cfg.baudrate);

    for i in 0..4 {
        let id_mask = FCanIdMaskConfig {
            filter_index: i,
            frame_type: FCanFrameType::Extended,
            id: 0x023,
            mask: 0x1FFFFFFF,
        };
        CAN0.lock().set_id_mask_filter(&id_mask).ok();
    }

    CAN0.lock().enable_id_mask_filter();
    info!("CAN0 configured id mask filter");    
    CAN0.lock().set_can_mode(true); // 设置为正常模式
    CAN0.lock().set_enable(true);
    info!("CAN0 init end status ")

}



pub fn send_test_frame(id: u32, standard: bool) -> Result<(), &'static str> {
    let mut frame = FCanFrame::new();
    frame.canid = id;
    frame.candlc = 8; //Data Length Code: 0-8 for CAN, 
    if standard == true{
        frame.canid = frame.canid & 0x000007FF;
    } else {
        frame.canid = frame.canid | 0x80000000;
    }
    //frame.flags = if use_canfd { CANFD_BRS } else { 0 };
    
    // Fill test data
    for i in 0..frame.candlc {
        frame.data[i as usize] = i as u8;
        info!("data[{}] = {}", i, frame.data[i as usize]);
    }

    let mut can0 = CAN0.lock();

    can0.send_frame(&frame)
}


pub fn receive_frames() -> Result<(), &'static str> {
    let mut timeout = 100;
    let mut frame = FCanFrame::new();
    
    // 等待RX FIFO有数据，参考C代码的超时机制
    while CAN0.lock().is_rx_fifo_empty() && timeout > 0 {
        timeout -= 1;
        // 简单的延时等待，模拟C代码中的 for (volatile int i = 0; i < 10000000; i++)
        for _i in 0..1000000 {
            unsafe { core::ptr::read_volatile(&0u32); }
        }
    }
    if timeout == 0 {
        error!("Timeout waiting for CAN frame");
        return Ok(());
    }
    
    
    // 接收帧数据
    match CAN0.lock().recv_frame(&mut frame) {
        Ok(_) => {
            info!("CAN recv id is {:#x}", frame.canid);
            info!("CAN recv dlc is {}", frame.candlc);
            info!("CAN recv data is: {:02x?}", &frame.data[..frame.candlc as usize]);
        },
        Err(e) => {
            error!("Failed to receive frame: {}", e);
        }
    }
    
    Ok(())
}

/* 
pub fn init_can1() {

    info!("Initializing CAN controllers...");
    
    // Initialize CAN1
    let can1_res = CAN1.lock().init();
    if let Ok(_) = can1_res {
        info!("CAN1 initialized successfully");
    } else {
        error!("Failed to initialize CAN1");
    }
    CAN1.lock().set_enable(false);
    info!("CAN1 disabled for configuration");
    CAN1.lock().set_canfd_enable(true);
    info!("CAN1 CAN FD enabled");
    CAN1.lock().set_can_mode(1); // 设置为正常模式
    info!("CAN1 set to normal mode");

    info!("Starting CAN loopback test...");
        // 设置仲裁段波特率 1000000 (系统时钟50MHz)
    let arb_cfg = FCanBaudrateConfig {
        segment: FCanSegmentType::Arbitration,
        auto_calc: true,
        baudrate: 1_000_000,
        
        sample_point: 0,
        prop_seg: 0,         // 不能为0，最小值为1
        phase_seg1: 0,       // 采样点70%: (1+1+5)/10=70%
        phase_seg2: 0,       // 剩余时间量子
        sjw: 0,              // 同步跳跃宽度
        brp: 0,              // 50MHz/(5×10) = 1Mbps
        
    };
    CAN1.lock().set_baudrate(&arb_cfg).ok();

    // 设置数据段波特率 1000000 (系统时钟50MHz)
    let dat_cfg = FCanBaudrateConfig {
        segment: FCanSegmentType::Data,
        auto_calc: true,
        baudrate: 1_000_000,
        sample_point: 0,
        prop_seg: 0,         // 不能为0，最小值为1
        phase_seg1: 0,       // 采样点70%: (1+1+5)/10=70%
        phase_seg2: 0,       // 剩余时间量子
        sjw: 0,              // 同步跳跃宽度
        brp: 0,              // 50MHz/(5×10) = 1Mbps
    };
    CAN1.lock().set_baudrate(&dat_cfg).ok();
    info!("CAN1 update  baudrate use calc configured ");
    
    CAN1.lock().set_enable(false);
    for i in 0..4{
        let id_mask = FCanIdMaskConfig {
            filter_index: i,
            frame_type: FCanFrameType::Standard,
            id: 0x000,
            mask: 0x1FFFFFFF,
        };
        CAN1.lock().set_id_mask_filter(&id_mask).ok();
    }

    CAN1.lock().enable_id_mask_filter();
    info!("CAN1 configured id mask filter");
    CAN1.lock().set_enable(true);
    info!("CAN1 configured for loopback test");
    info!("CAN1 baudrate set: arbitration {}, data {}", arb_cfg.baudrate, dat_cfg.baudrate);
}

pub fn send_test_frame_can1(id: u32, standard: bool) -> Result<(), &'static str> {
    let mut frame = FCanFrame::new();
    frame.canid = id;
    frame.candlc = 8; //Data Length Code: 0-8 for CAN, 
    if standard == true{
        frame.canid = frame.canid & 0x000007FF;
    } else {
        frame.canid = frame.canid | 0x80000000;
    }
    //frame.flags = if use_canfd { CANFD_BRS } else { 0 };
    
    // Fill test data
    for i in 0..frame.candlc {
        frame.data[i as usize] = i as u8;
        info!("data[{}] = {}", i, frame.data[i as usize]);
    }

    let mut can1 = CAN1.lock();

    can1.send_frame(&frame)
}

pub fn receive_frames_can1() -> Result<(), &'static str> {
    let mut timeout = 100;
    let mut frame = FCanFrame::new();
    
    // 等待RX FIFO有数据，参考C代码的超时机制
    while CAN1.lock().is_rx_fifo_empty() && timeout > 0 {
        timeout -= 1;
        // 简单的延时等待，模拟C代码中的 for (volatile int i = 0; i < 10000000; i++)
        for _i in 0..1000000 {
            unsafe { core::ptr::read_volatile(&0u32); }
        }
    }
    if timeout == 0 {
        error!("Timeout waiting for CAN frame");
        return Ok(());
    }
    
    
    // 接收帧数据
    match CAN1.lock().recv_frame(&mut frame) {
        Ok(_) => {
            info!("CAN recv id is {:#x}", frame.canid);
            info!("CAN recv dlc is {}", frame.candlc);
            info!("CAN recv data is: {:02x?}", &frame.data[..frame.candlc as usize]);
        },
        Err(e) => {
            error!("Failed to receive frame: {}", e);
        }
    }
    
    Ok(())
}

*/