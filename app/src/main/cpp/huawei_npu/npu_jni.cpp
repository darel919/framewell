#include <jni.h>

#include <algorithm>
#include <cmath>
#include <cstdint>
#include <cstring>
#include <limits>
#include <map>
#include <memory>
#include <mutex>
#include <stdexcept>
#include <string>
#include <vector>

#include "HiAiModelManagerService.h"

namespace {

constexpr uint32_t kTimeoutMs = 10000;
constexpr char kModelNameKey[] = "model_name";
constexpr char kIllegalState[] = "java/lang/IllegalStateException";

struct Session {
    std::mutex runLock;
    hiai::AiModelMngerClient client;
    std::string name;
    std::vector<std::shared_ptr<hiai::AiTensor>> inputs;
    std::vector<std::shared_ptr<hiai::AiTensor>> outputs;
    size_t inputElements = 0;
    size_t outputElements = 0;
};

std::mutex registryLock;
std::map<jlong, std::shared_ptr<Session>> sessions;
jlong nextHandle = 1;

class JavaString {
public:
    JavaString(JNIEnv* env, jstring value)
        : env_(env), value_(value), chars_(env->GetStringUTFChars(value, nullptr)) {}

    ~JavaString() {
        if (chars_ != nullptr) {
            env_->ReleaseStringUTFChars(value_, chars_);
        }
    }

    JavaString(const JavaString&) = delete;
    JavaString& operator=(const JavaString&) = delete;

    std::string str() const {
        if (chars_ == nullptr) {
            throw std::runtime_error("A Java string could not be read");
        }
        return chars_;
    }

private:
    JNIEnv* env_;
    jstring value_;
    const char* chars_;
};

void check(hiai::AIStatus status, const char* step) {
    if (status != hiai::AI_SUCCESS) {
        throw std::runtime_error(std::string(step) + " failed with status " + std::to_string(status));
    }
}

void throwIllegalState(JNIEnv* env, const char* message) {
    if (env->ExceptionCheck()) {
        return;
    }
    jclass type = env->FindClass(kIllegalState);
    if (type != nullptr) {
        env->ThrowNew(type, message);
    }
}

void throwCurrent(JNIEnv* env) {
    try {
        throw;
    } catch (const std::exception& failure) {
        throwIllegalState(env, failure.what());
    } catch (...) {
        throwIllegalState(env, "The Huawei NPU failed with an unknown error");
    }
}

size_t elementCount(const hiai::TensorDimension& dimension) {
    const std::vector<uint32_t> dims = dimension.GetDims();
    if (dims.empty()) {
        return 0;
    }
    size_t count = 1;
    for (uint32_t dim : dims) {
        if (dim == 0 || count > static_cast<size_t>(std::numeric_limits<jsize>::max()) / dim) {
            return 0;
        }
        count *= dim;
    }
    return count;
}

std::shared_ptr<hiai::AiTensor> makeTensor(const hiai::TensorDimension& dimension) {
    auto tensor = std::make_shared<hiai::AiTensor>();
    check(tensor->Init(&dimension, hiai::HIAI_DATATYPE_FLOAT32), "AiTensor::Init");
    return tensor;
}

std::shared_ptr<Session> openSession(const std::string& path, const std::string& name) {
    auto session = std::make_shared<Session>();
    session->name = name;
    check(session->client.Init(nullptr), "Init");
    auto description = std::make_shared<hiai::AiModelDescription>(
        name,
        hiai::AiModelDescription_Frequency_HIGH,
        hiai::HIAI_FRAMEWORK_NONE,
        hiai::HIAI_MODELTYPE_OFFLINE,
        hiai::AiModelDescription_DeviceType_NPU);
    check(description->SetModelPath(path), "SetModelPath");
    std::vector<std::shared_ptr<hiai::AiModelDescription>> models{description};
    check(session->client.Load(models), "Load");
    std::vector<hiai::TensorDimension> inputDims;
    std::vector<hiai::TensorDimension> outputDims;
    check(session->client.GetModelIOTensorDim(name, inputDims, outputDims), "GetModelIOTensorDim");
    if (inputDims.size() != 1 || outputDims.size() != 1) {
        throw std::runtime_error("The Huawei model must have one input and one output tensor");
    }
    session->inputElements = elementCount(inputDims.front());
    session->outputElements = elementCount(outputDims.front());
    if (session->inputElements == 0 || session->outputElements == 0) {
        throw std::runtime_error("The Huawei model has an invalid tensor size");
    }
    session->inputs.push_back(makeTensor(inputDims.front()));
    session->outputs.push_back(makeTensor(outputDims.front()));
    return session;
}

std::shared_ptr<Session> findSession(jlong handle) {
    std::lock_guard<std::mutex> guard(registryLock);
    auto found = sessions.find(handle);
    if (found == sessions.end()) {
        throw std::runtime_error("The Huawei NPU model is not open");
    }
    return found->second;
}

std::vector<float> readFloats(JNIEnv* env, jfloatArray array, size_t expected) {
    if (array == nullptr) {
        throw std::runtime_error("The Huawei model received no input");
    }
    const jsize length = env->GetArrayLength(array);
    if (static_cast<size_t>(length) != expected) {
        throw std::runtime_error("The Huawei model input has the wrong number of values");
    }
    std::vector<float> values(static_cast<size_t>(length));
    env->GetFloatArrayRegion(array, 0, length, values.data());
    if (env->ExceptionCheck()) {
        throw std::runtime_error("The Huawei model input could not be read");
    }
    return values;
}

jfloatArray writeFloats(JNIEnv* env, const std::vector<float>& values) {
    const jsize length = static_cast<jsize>(values.size());
    jfloatArray array = env->NewFloatArray(length);
    if (array == nullptr) {
        throw std::runtime_error("The output array could not be allocated");
    }
    env->SetFloatArrayRegion(array, 0, length, values.data());
    return array;
}

std::vector<float> runSession(Session& session, const std::vector<float>& input) {
    std::lock_guard<std::mutex> guard(session.runLock);
    auto* target = static_cast<float*>(session.inputs.front()->GetBuffer());
    if (target == nullptr || session.inputs.front()->GetSize() < input.size() * sizeof(float)) {
        throw std::runtime_error("The input tensor is too small");
    }
    std::memcpy(target, input.data(), input.size() * sizeof(float));
    hiai::AiContext context;
    context.AddPara(kModelNameKey, session.name);
    int32_t stamp = 0;
    check(session.client.Process(context, session.inputs, session.outputs, kTimeoutMs, stamp), "Process");
    const auto* source = static_cast<const float*>(session.outputs.front()->GetBuffer());
    if (source == nullptr || session.outputs.front()->GetSize() < session.outputElements * sizeof(float)) {
        throw std::runtime_error("The output tensor is too small");
    }
    const auto* end = source + session.outputElements;
    if (!std::all_of(source, end, [](float value) { return std::isfinite(value); })) {
        throw std::runtime_error("The Huawei model returned a non-finite output");
    }
    return std::vector<float>(source, end);
}

}

extern "C" JNIEXPORT jlong JNICALL
Java_app_framewell_ml_npu_HuaweiNpuNative_open(JNIEnv* env, jobject, jstring modelPath, jstring modelName) {
    try {
        const std::string path = JavaString(env, modelPath).str();
        const std::string name = JavaString(env, modelName).str();
        std::shared_ptr<Session> session = openSession(path, name);
        std::lock_guard<std::mutex> guard(registryLock);
        const jlong handle = nextHandle++;
        sessions.emplace(handle, session);
        return handle;
    } catch (...) {
        throwCurrent(env);
    }
    return 0;
}

extern "C" JNIEXPORT jfloatArray JNICALL
Java_app_framewell_ml_npu_HuaweiNpuNative_run(JNIEnv* env, jobject, jlong handle, jfloatArray input) {
    try {
        const auto session = findSession(handle);
        const std::vector<float> values = readFloats(env, input, session->inputElements);
        const std::vector<float> result = runSession(*session, values);
        return writeFloats(env, result);
    } catch (...) {
        throwCurrent(env);
    }
    return nullptr;
}

extern "C" JNIEXPORT void JNICALL
Java_app_framewell_ml_npu_HuaweiNpuNative_close(JNIEnv* env, jobject, jlong handle) {
    try {
        std::shared_ptr<Session> session;
        {
            std::lock_guard<std::mutex> guard(registryLock);
            auto found = sessions.find(handle);
            if (found == sessions.end()) {
                return;
            }
            session = found->second;
            sessions.erase(found);
        }
        std::lock_guard<std::mutex> guard(session->runLock);
        session->client.UnLoadModel();
    } catch (...) {
        throwCurrent(env);
    }
}

extern "C" JNIEXPORT jstring JNICALL
Java_app_framewell_ml_npu_HuaweiNpuNative_version(JNIEnv* env, jobject) {
    try {
        hiai::AiModelMngerClient client;
        check(client.Init(nullptr), "Init");
        const char* version = client.GetVersion();
        return env->NewStringUTF(version != nullptr ? version : "");
    } catch (...) {
        throwCurrent(env);
    }
    return nullptr;
}
